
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
use std::fs::{self, File};
use std::io::{self, Read, Write,Error, ErrorKind,BufWriter};
use std::time::Instant;
use num_bigint::BigInt;


fn salvar_csv(caminho: &str, vetor_arquivo: &[(u64, usize, f64)]) -> std::io::Result<()> {
    let arquivo = File::create(caminho)?;
    let mut escritor = BufWriter::new(arquivo);

    writeln!(escritor, "tamanho,run,real_seconds")?;

    for &(threads, run, real_seconds) in vetor_arquivo {
        writeln!(escritor, "{},{},{:.3}", threads, run, real_seconds)?;
    }

    escritor.flush()?;
    Ok(())
}

fn ler_arquivo(nome_arquivo: &str) -> Result<String,io::Error>{
    let mut conteudo: String = String::new();
    let mut arquivo = File::open(nome_arquivo)?;
    arquivo.read_to_string(&mut conteudo)?;
    Ok(conteudo)
}


const PEQUENOS: [u32; 15] = [3,5,7,11,13,17,19,23,29,31,37,41,43,47,53];

fn tem_fator_pequeno(n: &BigInt) -> bool {
    for &p in PEQUENOS.iter() {
        let pb = BigInt::from(p);
        if n == &pb { return false; }
        if n % &pb == BigInt::from(0) { return true; }
    }
    false
}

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



fn abs_diff(a: &BigInt, b: &BigInt) -> BigInt {
    if a >= b {
        a - b
    } else {
        b - a
    }
}

fn g(x: &BigInt, c: &BigInt, n: &BigInt) -> BigInt {
    (x * x + c) % n
}

fn pollard_rho(chave: (&BigInt, &BigInt)) -> Option<(BigInt, BigInt)> {
    let n = chave.0;
    let um = BigInt::from(1);
    let dois = BigInt::from(2);

    if *n <= um {
        return None;
    }
    if n % 2 == BigInt::from(0) {
        return Some((dois, n / BigInt::from(2)));
    }

    for tentativa in 0..10 {
        let mut x = BigInt::from(2 + tentativa);
        let mut y = x.clone();
        let c = BigInt::from(1 + tentativa);
        let mut d = um.clone();

        while d == um {
            x = g(&x, &c, n);
            let passo_y = g(&y, &c, n);
            y = g(&passo_y, &c, n);

            let diff = abs_diff(&x, &y);
            let (mdc, _, _) = euclides_estendido(&diff, n);
            d = mdc;
        }

        if &d < n {
            let q = n / &d;
            return Some((d, q));
        }
    }

    None
}

fn quebrar_forca_bruta(chave: (&BigInt, &BigInt)) -> Option<(BigInt, BigInt)> {
    let n = chave.0;
    let quatro = BigInt::from(4);
    let zero = BigInt::from(0);
    let dois = BigInt::from(2);

    if *n < quatro {
        return None;
    }

    if n % &dois == zero {
        let q = n / &dois;
        return Some((dois, q));
    }

    let limite = n.sqrt();
    let mut d = BigInt::from(3);

    while d <= limite {
        if n % &d == zero {
            let q = n / &d;
            return Some((d, q));
        }
        d += &dois;
    }

    None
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
fn eh_primo_probabilistico(n: &BigInt, k: u32) -> bool {
    let um = BigInt::from(1);
    let dois = BigInt::from(2);
    let tres = BigInt::from(3);

    if *n <= um {
        return false;
    }
    if *n == dois || *n == tres {
        return true;
    }
    if n % &dois == BigInt::from(0) {
        return false;
    }

    let n_menos_um = n - &um;
    let mut d = n_menos_um.clone();
    let mut s: u32 = 0;

    while &d % &dois == BigInt::from(0) {
        d /= &dois;
        s += 1;
    }

    let limite_max = n - &dois;
    let bits = n.bits();
    let mut r = rng();

    'bases: for _ in 0..k {
        let a = loop {
            let candidato = r.random_bigint_range(&dois, &limite_max);
            if candidato >= dois && candidato <= limite_max {
                break candidato;
            }
        };

        let mut x = a.modpow(&d, n);
        if x == um || x == n_menos_um {
            continue 'bases;
        }

        for _ in 1..s {
            x = x.modpow(&dois, n);
            if x == n_menos_um {
                continue 'bases;
            }
            if x == um {
                return false;
            }
        }

        return false;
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


fn gerar_primo(tamanho_primos: u64) -> Option<BigInt>{
    let mut r = rng();
    let mut primo = r.random_bigint(tamanho_primos);
    let mut counter:usize = 0;

    if &primo % 2 == BigInt::from(0){
        primo += 1;
    }

    while tem_fator_pequeno(&primo) || !eh_primo_probabilistico(&primo, 10) {
        primo += 2;
        counter+=1;
        if counter == 10000{
            println!("Break\n");
            return  None;
        }
    }

    Some(primo)
}

fn gerar_chaves_rsa(tamanho_primos: u64) -> (BigInt,BigInt,BigInt){
    
    let mut r = rng();
    let mut pp: Option<BigInt> = gerar_primo(tamanho_primos);
    while pp == None{
        pp = gerar_primo(tamanho_primos);
    }
    let p = pp.unwrap().clone();
    let mut qq: Option<BigInt> = gerar_primo(tamanho_primos);
    while qq == None{
        qq = gerar_primo(tamanho_primos);
    }
    let q = qq.unwrap().clone();

    println!("Primos gerados\n");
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

fn ler_bytes_arquivo(nome_arquivo: &str) -> io::Result<Vec<u8>> {
    let mut arquivo = File::open(nome_arquivo)?;
    let mut buffer = Vec::new();
    arquivo.read_to_end(&mut buffer)?;
    Ok(buffer)
}

fn tamanhos_bloco(n: &BigInt) -> (usize, usize) {
    let bits = n.bits() as usize;
    let tam_claro = (bits - 1) / 8;    
    let tam_cifrado = (bits + 7) / 8;
    (tam_claro, tam_cifrado)
}

fn criptografar_arquivo(nome_arquivo: &str,arquivo_saida: &str, chave:(&BigInt, &BigInt)) -> io::Result<()>{
   
    // 1 - Dividir chunk da mensagem
    // 2 - Converter chunk para valor númerico
    // 3 - Criptografar
    // 4 - Dar append da parte criptografada  no arquivo de saida.

    let bytes_arquivo = ler_bytes_arquivo(nome_arquivo)?;
    let (tam_claro, tam_cifrado) = tamanhos_bloco(chave.0);
    assert!(tam_claro >= 1, "n pequeno demais: use primos maiores");

    let mut saida = File::create(arquivo_saida)?;
    saida.write_all(&(bytes_arquivo.len() as u64).to_be_bytes())?;

    for chunk in bytes_arquivo.chunks(tam_claro) {
        let m = BigInt::from_bytes_be(Sign::Plus, chunk);
        let c = criptografar(chave, m);
        let (_, c_bytes) = c.to_bytes_be();

        if c_bytes.len() < tam_cifrado {
            saida.write_all(&vec![0u8; tam_cifrado - c_bytes.len()])?;
        }
        saida.write_all(&c_bytes)?;
    }
    Ok(())
}


fn descriptografar_arquivo(arquivo_criptografado: &str, arquivo_saida: &str,chave_privada: (&BigInt, &BigInt)) -> io::Result<()> {
    let mut entrada = File::open(arquivo_criptografado)?;
    let n = chave_privada.0;

     let (tam_claro, tam_cifrado) = tamanhos_bloco(chave_privada.0);

    let mut len_buf = [0u8; 8];
    entrada.read_exact(&mut len_buf)?;
    let tamanho_original = u64::from_be_bytes(len_buf) as usize;

    let mut buf_bloco = vec![0u8; tam_cifrado];
    let mut resultado: Vec<u8> = Vec::with_capacity(tamanho_original);

    while resultado.len() < tamanho_original {
        entrada.read_exact(&mut buf_bloco)?;
        let c = BigInt::from_bytes_be(Sign::Plus, &buf_bloco);
        let m = descriptografar(chave_privada, c);
        let (_, m_bytes) = m.to_bytes_be();

        // quantos bytes este bloco deve ter (o último pode ser menor)
        let restante = tamanho_original - resultado.len();
        let tam_esperado = tam_claro.min(restante);

        // padding com zeros à esquerda até o tamanho esperado
        if m_bytes.len() < tam_esperado {
            resultado.extend(std::iter::repeat(0u8).take(tam_esperado - m_bytes.len()));
        }
        resultado.extend_from_slice(&m_bytes);
    }

    resultado.truncate(tamanho_original);
    fs::write(arquivo_saida, &resultado)?;
    Ok(())
}


fn salva_chave(arquivo_saida: &str, chave: (&BigInt, &BigInt)) -> io::Result<()> {
    let conteudo = format!("{:x}\n{:x}\n", chave.0, chave.1);
    fs::write(arquivo_saida, conteudo)
}

fn carrega_chave(arquivo_entrada: &str) -> io::Result<(BigInt, BigInt)> {
    let conteudo = fs::read_to_string(arquivo_entrada)?;
    let mut linhas = conteudo.lines();

    let n_str = linhas.next().ok_or_else(|| Error::new(ErrorKind::InvalidData, "arquivo vazio"))?;
    let exp_str = linhas.next().ok_or_else(|| Error::new(ErrorKind::InvalidData, "falta expoente"))?;

    let n = BigInt::parse_bytes(n_str.trim().as_bytes(), 16).ok_or_else(|| Error::new(ErrorKind::InvalidData, "n invalido"))?;
    let exp = BigInt::parse_bytes(exp_str.trim().as_bytes(), 16).ok_or_else(|| Error::new(ErrorKind::InvalidData, "expoente invalido"))?;

    Ok((n, exp))
}

fn main() {
   
    let mut vetor_arquivo: Vec<(u64, usize, f64)> = Vec::new();
    let args: Vec<String> = env::args().collect();
    let mut r = rng();

    let v_bits = [8,16,32,64,128,256,512,1024,2048,4096];
    let n:BigInt;
    let e:BigInt;
    let d: BigInt;

    //Rodar testes
    let chave_publica: (&BigInt, &BigInt);
    let chave_privada: (&BigInt, &BigInt);

    // print!("Gerando chaves\n");
    // (n,e,d) = gerar_chaves_rsa(8);

    // chave_publica = (&n,&e);
    // let mut chave_temporaria: (BigInt, BigInt);

    // println!("Rodando testes gerando chaves");
    // for i in v_bits{
    //     println!("primos de {}", i);
    //     for j in 1..=10{
    //         let inicio = Instant::now();
    //         while chave_temporaria != chave_privada
    //         chave_temporaria = quebrar_forca_bruta(chave_publica).unwrap();

    //         vetor_arquivo.push((i,j,inicio.elapsed().as_secs_f64()));
    //     }
    // }

    // salvar_csv("tempo_salvo_quebrar_chave8.txt", &vetor_arquivo);


    // let chave_publica: (&BigInt, &BigInt);
    // let chave_privada: (&BigInt, &BigInt);
 
    // Chave publica = (n,e)
    // Chave privada = (n,d)
    // print!("Gerando chaves\n");
    // (n,e,d) = gerar_chaves_rsa();

    // chave_publica = (&n,&e);
    // chave_privada = (&n, &d);

    // print!("Criptografando\n");
    // criptografar_arquivo("entrada.txt", "saidaTeste.txt", chave_publica);
    // print!("{} \n {} \n {} \n",n,e,d);

    // print!("Descriptografando\n");
    // descriptografar_arquivo("saidaTeste.txt", "saidaLimpa.txt", chave_privada);
    // let mut n1 = r.random_bigint(2048);
    // let mut n2 = r.random_bigint(2048);

    // let a = euclides_estendido(&n1, &n2);


    if args[1] == "-g"{
           let chave_publica: (&BigInt, &BigInt);
        let chave_privada: (&BigInt, &BigInt);
        let bits: u64 = args[2].parse::<u64>().unwrap();
        
        (n,e,d) = gerar_chaves_rsa(bits);

        chave_publica = (&n,&e);
        chave_privada = (&n, &d);
        salva_chave("key.priv", chave_privada);
        salva_chave("key.pub", chave_publica);
    }
    else if args[1] == "-c" {
        let (n_pub, e_pub) = carrega_chave(args[2].as_str()).unwrap();
        criptografar_arquivo("entrada.txt", "saida.bin", (&n_pub, &e_pub));
    }else if args[1] == "-d"{
        let (n_priv, e_priv) = carrega_chave(args[2].as_str()).unwrap();
        descriptografar_arquivo("saida.bin", "saidaaaaa.txt", (&n_priv, &e_priv));
    }else if args[1] == "-qb"{
        let mut vetor_arquivo: Vec<(u64, usize, f64)> = Vec::new();
        let _args: Vec<String> = env::args().collect();

        let v_bits: [u64; 6] = [8,16,24,32,48,56];
        println!("Rodando testes de quebra de chave (força bruta)");

        for i in v_bits {
            println!("Primos/Módulo de {} bits", i);

            for j in 1..=4 {
                let (n, e, d_real) = gerar_chaves_rsa(i);
                let chave_publica = (&n, &e);

                let inicio = Instant::now();

        
                let (p, q) = quebrar_forca_bruta(chave_publica)
                    .expect("Falha ao fatorar N");

      
                let phi = (&p - 1) * (&q - 1);
                let d_encontrado = modulo_inverso(&e, &phi)
                    .expect("Falha ao calcular inverso modular");

                let duracao = inicio.elapsed().as_secs_f64();

                assert_eq!(d_encontrado, d_real, "Chave privada recuperada incorreta!");

                vetor_arquivo.push((i, j, duracao));
            }
        }

        salvar_csv("tempo_salvo_quebrar_bruto.csv", &vetor_arquivo);
        println!("Benchmark finalizado!");
    }else if args[1] == "-qh" {
        let mut vetor_arquivo: Vec<(u64, usize, f64)> = Vec::new();
        let _args: Vec<String> = env::args().collect();

        
        let v_bits: [u64; 5] = [8,16,24,32,48];

        println!("Rodando testes de quebra de chave (força bruta)");

        for i in v_bits {
            println!("Primos/Módulo de {} bits", i);

            for j in 1..=4 {
                let (n, e, d_real) = gerar_chaves_rsa(i);
                let chave_publica = (&n, &e);

                let inicio = Instant::now();

                let (p, q) = pollard_rho(chave_publica).expect("Falha ao fatorar N");

                let phi = (&p - 1) * (&q - 1);
                let d_encontrado = modulo_inverso(&e, &phi).expect("Falha ao calcular inverso modular");

                let duracao = inicio.elapsed().as_secs_f64();

                assert_eq!(d_encontrado, d_real, "Chave privada recuperada incorreta!");

                vetor_arquivo.push((i, j, duracao));
            }
        }

        salvar_csv("tempo_salvo_quebrar_rho.csv", &vetor_arquivo);
        println!("Benchmark finalizado!");
        }else{
            println!("Usage: cargo run -- flag [argumentos]");
            std::process::exit(1);
        }
    
}
