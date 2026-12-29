fn main() {
    let path = std::env::args().nth(1).unwrap();
    let data = std::fs::read(path).unwrap();
    for bits in [65536, 262144, 524288, 1048576] {
        let mut table = NegativeBlocks::default();
        let mut hits = 0u64;
        let mut negatives = 0u64;
        let mut positives = 0u64;
        let mut pass = 1;
        for buf in data.chunks_exact(8) {
            let word = u64::from_le_bytes(buf.try_into().unwrap());
            if word == u64::MAX {
                println!(
                    "{bits} {pass} {negatives} {positives} {hits} {}",
                    table.slots.capacity() * std::mem::size_of::<Block>()
                );
                table = NegativeBlocks::default();
                hits = 0;
                negatives = 0;
                positives = 0;
                pass += 1;
                continue;
            }
            let receiver = (word >> 32) as u16;
            let target = (word as u32 >> 1) as u16;
            assert!(receiver < 4096 && target < 4096);
            let key = (u32::from(target) << 16) | u32::from(receiver / 64);
            let mask = 1u64 << (receiver % 64);
            let cached = table.contains(key, mask);
            if word & 1 == 1 {
                assert!(!cached);
                positives += 1;
            } else {
                negatives += 1;
                if cached {
                    hits += 1;
                } else {
                    table.insert(key, mask, bits / 64);
                }
            }
        }
        assert_eq!(pass, 3);
    }
}
