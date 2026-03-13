use std::io;
 fn main() -> io::Result<()>{
    let mut input = String::new();

    io::stdin().read_line(&mut input)?;
    let numero: f64 = input.trim().parse().unwrap();
    let resultado = sla(numero);
    println!("Você digitou {}", resultado);
    Ok(())
 }

 fn sla(a: f64) -> f64{
    a * 1.5
 }