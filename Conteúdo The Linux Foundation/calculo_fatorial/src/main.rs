//definição da função que calcula o fatorial de um número
/*A função recebe um parâmetro n, cujo tipo é u64 (número inteiro sem sinal de 64 bits)
e -> u64 indica que a função vai retornar um valor desse mesmo tipo */
fn factorial(n: u64) -> u64 {
    //
    //caso base: se n for 0 ou 1, o fatorial é 1
    if n == 0 || n == 1 {
        1 //retorna 1
    } else {
        //caso recursivo: calcula o fatorial chamando a função recursivamente
        n * factorial(n - 1)
    } //else
} //factorial

//definição da função main
fn main() {
    //declaração do número que será calculado o fatorial
    let number: u64 = 5; //let: declara a variável | u64 = 5 indica que a variável number é do tipo u64 e recebe o valor 5

    //chamada da função factorial e armazenamento do resultado
    let result = factorial(number); //chama a função factorial passando number como argumento e armazena o resultado na variável result

    //imprimindo o resultado no console
    println!("O Fatorial de {} é {}", number, result); //{} são placeholders para os valores das variáveis number e result
} //main
