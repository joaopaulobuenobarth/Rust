use std::io;

fn main() -> io::Result<()> {
    let mut input = String::new();

    io::stdin().read_line(&mut input);
    let numero: i32 = input.trim().parse().unwrap();
    let resultado = idade(numero);
    println!("Você tem ou fara: {} anos", resultado);
    Ok(())

}

fn idade(numero: i32) -> i32{
    2026 - numero
}