use std::io;
use rand::Rng;

fn main() {
    println!("Bem vindos ao mundo de albion online, você ve um oponente digno denomidade de arque-mago. O que você faz?\n1.Lutar     2.Fugir");
    let mut input = String::new();
    
    io::stdin().read_line(&mut input).expect("Erro na leitura");
    let resposta = input.trim();
    
    verificar_respostas(resposta);


}

fn verificar_respostas(resposta: &str) {
    if resposta == "1" || resposta == "Lutar" {
        combate()
    } else {
        println!("Você tenta fugir");

        let mut rng = rand::thread_rng();
        let fugiu: bool = rng.r#gen();

        if fugiu {
            println!("Você conseguiu escapar");
        } else {
            println!("vai ter que lutar vagabundo");
            combate()
        }
    }
}

fn combate() {
    let mut vida_player = 100;
    let mut vida_arquemago = 100;
    
    let mut rng = rand::thread_rng();
    while vida_arquemago > 0 && vida_player > 0 {
        vida_player -= 11;
        println!("Vida do player: {}", vida_player);
        if vida_player <= 0 {
            println!("O arquemago era muito pirocudo");
            break;
        }
        let ataque = rng.gen_range(1..=20);
        vida_arquemago -= ataque;
        println!("Vida do arquemago: {}", vida_arquemago);
        if vida_arquemago <= 0{
            println!("O player ganhou");
            break;
        }
    }
}
