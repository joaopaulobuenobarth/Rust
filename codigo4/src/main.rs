use std::io;

fn main() -> io::Result<()>{
    let mut input = String::new();
    
    println!("Qual seu nome?");

    io::stdin().read_line(&mut input);
    let nome = input.trim();
    println!("Ola {} como foi seu dia?", nome);
    input.clear();
    io::stdin().read_line(&mut input);
    let dia = input.trim();
    if dia == "bom"{
        println!("Que bom por mais dias assim.")
    } else if dia == "ruim" {
        println!("Tadinho")
    } else {
        println!("vai se foder nego")
    }


    Ok(())
}
