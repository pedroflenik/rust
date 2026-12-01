
/*1 - Implementar num_bigint
  

*/
/*

Flags -c | criptografar
      -d | Descriptografar
      -qb | quebrar força bruta
      -qh | quebrar heuristica
      Fornecer gráficos com os tempos de execução da geração das chaves e dos dois procedimentos de fatoração
para inteiros com 𝑛 bits 8 16 32 64 128 512 1024 2048 4096.
*/

use std::env;
use std::io::BufReader;
use rand::{Rng, rng};
use rand::{SeedableRng, rngs::SmallRng};
use num_bigint::*;



fn eh_primo_forca_bruta(n: u128) -> bool{
    if n <= 1{
        return false;
    }
    if n == 2{
        return true;
    }
    if n % 2 == 0{
        return false;
    }else{
        for i in (3..n.isqrt()).step_by(2){
            if n % i == 0 {
                return false;
            }
        }
    }
    true
}

fn modulo_inverso(n: &BigInt, m: &BigInt) -> Option<BigInt> {
    if *m <= BigInt::from(1) {
        return None;
    }

    let (mdc, x, _y) = euclides_estendido(n, m);

    if mdc != BigInt::from(1) {
        return None;
    }

    let mut res = x % m;
    if res < BigInt::from(0) {
        res += m;
    }

    Some(res)
}

/// N -> Valor a ser testado | k -> numero repetiçoes
fn eh_primo_probabilistico(n: &BigInt, k: u32) -> bool { // TODO: Trocar para miller rabin
    let dois = BigInt::from(2);
    let tres = BigInt::from(3);

    if *n <= BigInt::from(1) {
        return false;
    }
    if *n == dois || *n == tres {
        return true;
    }
   

    if n % &dois == BigInt::from(0) {
        return false;
    }

    let mut r = rng();
    let exp = n - BigInt::from(1);
    let limite_max = n - &dois; 
    let bits = n.bits();

    for _ in 0..k {
        
        let x = loop {
            let candidato = r.random_bigint(bits as u64);
            if candidato >= dois && candidato <= limite_max {
                break candidato;
            }
        };

        let res = x.modpow(&exp, n);
        if res != BigInt::from(1) {
            return false;
        }
    }

    true
}

fn euclides_estendido(n1: &BigInt, n2: &BigInt) -> (BigInt, BigInt, BigInt) {
    let mut r_ant = n1.clone();
    let mut r_atual = n2.clone();

    let mut x_ant = BigInt::from(1);
    let mut x_atual = BigInt::from(0);

    let mut y_ant = BigInt::from(0);
    let mut y_atual = BigInt::from(1);

    while r_atual != BigInt::from(0) {
        let quociente = &r_ant / &r_atual;
        let resto = &r_ant % &r_atual;

        r_ant = r_atual;
        r_atual = resto;

        let novo_x = &x_ant - &quociente * &x_atual;
        x_ant = x_atual;
        x_atual = novo_x;

        let novo_y = &y_ant - &quociente * &y_atual;
        y_ant = y_atual;
        y_atual = novo_y;
    }

    (r_ant, x_ant, y_ant)
}


fn gerar_primo(tamanho_primos: u64) -> BigInt{
    let mut r = rng();
    let mut primo = r.random_bigint(tamanho_primos);

    if &primo % 2 == BigInt::from(0){
        primo += 1;
    }

    while eh_primo_probabilistico(&primo, 60) == false{
        primo += 2;
    }

    primo
}

fn gerar_chaves_rsa() -> (BigInt,BigInt,BigInt){
    let tamanho_primos: u64 = 1024;
    let mut r = rng();
    let p: BigInt = gerar_primo(tamanho_primos);
    let q: BigInt = gerar_primo(tamanho_primos);


    let n:BigInt = &p * &q;

    let etf: BigInt = (&p - 1) * (&q - 1);

    let low = BigInt::from(2);
    let high = etf.clone();
    let mut mdc = BigInt::ZERO;

    let mut e = r.random_bigint_range(&low, &high);

    if &e % 2 == BigInt::from(0){
       e += 1;
    }

    (mdc, _, _) = euclides_estendido(&e, &etf);

    while mdc != BigInt::from(1){
        e = r.random_bigint_range(&low, &high);
        if &e % 2 == BigInt::from(0){
            e += 1;
        }
        (mdc, _, _) = euclides_estendido(&e, &etf);
    }

    let d = modulo_inverso(&e, &etf);


    // Publica (n,e) privada (n,d)
    (n,e,d.unwrap())
}


fn potencia_mod(base: &BigInt, potencia: &BigInt, m: &BigInt) -> BigInt {
    if *m == BigInt::from(1) {
        return BigInt::from(0);
    }

    let mut res = BigInt::from(1);
    let mut base = base % m;
    let mut exp = potencia.clone();
    let two = 2.to_bigint().unwrap();

    while exp > BigInt::from(0) {
        if (&exp & BigInt::from(1)) == BigInt::from(1) {
            res = (&res * &base) % m;
        }
        base = (&base * &base) % m;
        exp /= &two;
    }

    res
}

fn criptografar(chave:(&BigInt, &BigInt), text_numerico: BigInt) -> BigInt{
    return potencia_mod(&text_numerico, chave.1, chave.0);
}

fn descriptografar(chave:(&BigInt, &BigInt), text_numerico: BigInt)  -> BigInt {
    return potencia_mod(&text_numerico, chave.1, chave.0);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut r = rng();

    let n:BigInt;
    let e:BigInt;
    let d: BigInt;

    let chave_publica: (&BigInt, &BigInt);
    let chave_privada: (&BigInt, &BigInt);
    // Chave publica = (n,e)
    // Chave privada = (n,d)
    (n,e,d) = gerar_chaves_rsa();

    chave_publica = (&n,&e);
    chave_privada = (&n, &d);
    
    print!("{} \n {} \n {} \n",n,e,d);
    // let mut n1 = r.random_bigint(2048);
    // let mut n2 = r.random_bigint(2048);

    // let a = euclides_estendido(&n1, &n2);



    // println!("a == {:?}",a);


    // if args[1] == "-c" {
    //     print!("criptografar");
    // }else if args[1] == "-d"{
    //     print!("descriptografar");
    // }else if args[1] == "-qb"{
    //     print!("Querbrar bruto");
    // }else if args[1] == "-qh" {
    //     print!("Quebrar heuristica");
    // }else{
    //     println!("Usage: cargo run -- flag [argumentos]");
    //     std::process::exit(1);
    // }
    
}
