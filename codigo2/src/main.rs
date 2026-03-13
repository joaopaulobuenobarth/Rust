//calculadora de celsius para kelvin
use std::io;

fn main() -> io::Result<()> {
    let mut input = String::new();

    io::stdin().read_line(&mut input)?;
    let numero: f64 = input.trim().parse().unwrap();
    let resultado = conversao(numero);
    println!("A conversão foi para {}c Kelvins", resultado);
    Ok(())
}

fn conversao(a: f64) -> f64{
    a + 273.0
}