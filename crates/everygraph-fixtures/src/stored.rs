/// One graph in every storage the sources read: the codec's bytes in the heap and in a
/// file, mapped and streamed in each read mode. The file is removed on drop.
pub struct Stored {
    /// The lists.
    pub lists: Lists,
    index: AdjacencyIndex,
    data: Vec<u8>,
    map: MmapSource,
    part: FileRange,
    path: PathBuf,
}

impl Drop for Stored {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

impl Stored {
    /// Writes the files under `dir`.
    #[must_use]
    pub fn new(lists: Lists, dir: &Path) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        std::fs::create_dir_all(dir).unwrap();
        let k = NEXT.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = dir.join(format!("determinism-{pid}-{k}.data"));
        let encoded = encode(&lists.offsets, &lists.targets).unwrap();
        std::fs::write(&path, &encoded.data).unwrap();
        let len = encoded.data.len() as u64;
        Self {
            index: AdjacencyIndex::parse(&encoded.index).unwrap(),
            data: encoded.data,
            map: MmapSource::open(&path).unwrap(),
            part: FileRange::new(&std::fs::File::open(&path).unwrap(), 0..len).unwrap(),
            path,
            lists,
        }
    }

    /// The source of `kind`.
    #[must_use]
    pub fn source(&self, kind: Kind) -> Any<'_> {
        let l = &self.lists;
        match kind {
            Kind::Raw => Any::Raw(Raw::new(&l.offsets, &l.targets).unwrap()),
            Kind::Heap => Any::Compressed(Compressed::new(
                Adjacency::new(&self.index, &self.data).unwrap(),
            )),
            Kind::Mapped => Any::Compressed(Compressed::mapped(&self.index, &self.map).unwrap()),
            Kind::Buffered => self.stream(ReadMode::Buffered).0,
            Kind::Direct => self.stream(ReadMode::Direct).0,
        }
    }

    /// The stream of the file in `mode`, and the read mode it reads in: a stream that
    /// cannot read direct reads buffered.
    #[must_use]
    pub fn stream(&self, mode: ReadMode) -> (Any<'_>, ReadMode) {
        let (data, got) = self.part.stream(mode);
        let stream = Compressed::streamed(&self.index, data, 0).unwrap();
        (Any::Compressed(stream), got)
    }
}

