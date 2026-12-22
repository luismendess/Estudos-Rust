//permite a inserção de valor no terminal
use std::io;

//função que calcula a sequência de fibonacci de forma recursiva
fn recursao_fibonacci(n: usize) -> u64 {
    if n <= 1 {
        return n as u64;
    }//if
    //n-1 faz a chamada recursiva para o próximo número da sequência, e n-2 faz a chamada recursiva para o número anterior
    recursao_fibonacci(n - 1) + recursao_fibonacci(n - 2)
}//recursao_fibonacci

fn fibonacci_dinamico(n: usize) -> u64 {
    let mut valores = vec![0, 1]; //vetor que armazena os valores da sequência de fibonacci. mut significa que o vetor pode ser modificado
    for i in 2..=n { //a estrutura 2.. significa que o loop vai de 2 até n
        valores.push(valores[i - 1] + valores[i - 2]); //adiciona o próximo valor da sequência de fibonacci no vetor
    }//for
    valores[n]
}//fibonacci_dinamico

fn main() {
    println!("Digite um número de 0 a 40: ");

    let mut entrada = String::new(); //cria uma variável mutável do tipo String para armazenar o valor digitado pelo usuário
    io::stdin().read_line(&mut entrada).expect("Erro ao ler");
    let n: usize = entrada.trim().parse().expect("Digite um número inteiro");

    if n > 40 {
        println!("Número muito grande!");
        return;
    }//if

    println!("Fibonacci recursivo: {}", recursao_fibonacci(n));
    println!("Fibonacci dinâmico: {}", fibonacci_dinamico(n));
}//main