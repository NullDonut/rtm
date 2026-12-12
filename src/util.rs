use rand::RngCore;

pub fn hash_gen<const N: usize>() -> String {
    let mut bytes = vec![0u8; N / 2];
    rand::thread_rng().fill_bytes(&mut bytes);
    let s: String = hex::encode(bytes);
    return s;
}
