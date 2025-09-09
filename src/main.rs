use rand::Rng;

fn main() {
    let chainlength: u64 = 1000000;
    let mut rng = rand::thread_rng();
    let bases = ['A', 'T', 'G', 'C'];
    let mut cadena = String::new();

    for _i in 0..chainlength {
        let base = bases[rng.gen_range(0..bases.len())];
        cadena.push(base)
    }
    println!("secuencia: \n {}", cadena)
}
