# Notas sobre Rust

Para inicializar um novo projeto Rust, você usa o comando `cargo new + nome_do_projeto`. Essa ação cria um novo diretório contendo arquivos essenciais estruturados da seguinte forma:

first_project/    
  |- Cargo.toml    
  |- src/main.rs   

Cargo.toml é o arquivo de configuração do projeto. Ele contém metadados importantes, como o nome, a versão, os autores e as dependências do projeto. Escrito em TOML (Tom's Obvious, Minimal Language), este arquivo também pode conter várias outras configurações específicas do projeto.

src/ é o diretório que contém os arquivos de código-fonte do projeto. Por padrão, o Cargo procura o arquivo de código principal chamado main.rs.

main.rs é o ponto de entrada do executável, este arquivo contém a função principal, que marca o início da execução do programa.

Para executar um programa, deve usar o comando `cargo run`.

## Quanto à estrutura do Cargo.toml

A seção [package] fornece metadados essenciais sobre o seu projeto Rust. Esta seção inclui campos como nome, versão e autores. Aqui está um exemplo:

[package]  
name = "first_project" *define o nome do projeto*  
version = "0.1.0"      *define a versão do projeto*  
authors = ["Tux Penguin <Tux@Linux.com>"] *define o(s) autor(es) do projeto*  

A tabela [dependencies] lista todos os crates externos dos quais seu projeto depende. Eles são especificados como pares chave-valor, onde a chave é o nome do crate e o valor indica a versão necessária.

[dependencies]  
rand = "0.8.4" *indica que o projeto tem a dependência de 'rand' naquela versão*

A seção [dev-dependencies] destina-se a dependências usadas exclusivamente para desenvolvimento e teste. Essas dependências não são incluídas como dependências regulares ao construir o pacote para uso normal.

[dev-dependencies]  
test_crate = "0.1.0"  

Se o seu projeto exigir um script de compilação personalizado, você pode especificá-lo no campo `build` dentro da seção `[package]`. Por exemplo, para referenciar um script `build.rs` localizado no diretório raiz:

[package]  
name = "first_project"  
version = "0.1.0"  
authors = ["Your Name <your@email.com>"]  
build = "build.rs" *indica o script que deve ser compilado*  

A seção [workspace] no arquivo Cargo.toml especifica os projetos que pertencem ao espaço de trabalho. Esses projetos são conhecidos como membros do espaço de trabalho.

[workspace]  
members = [  
    "first_project",  
    "Another_project",  
    "Third_project",  
]  

Neste exemplo, a Cargo gerencia os três projetos listados como membros do mesmo espaço de trabalho.
Os espaços de trabalho são particularmente úteis quando vários projetos Rust relacionados precisam ser desenvolvidos e mantidos em conjunto.

O arquivo Cargo.toml também pode conter configurações adicionais, como especificar a edição do Rust (por exemplo, 2018, 2021, 2024), configurações de documentação e outras configurações específicas do projeto. Por exemplo, a seguinte configuração especifica o Rust 2018 como a edição do projeto:

[package]  
name = "first_project"  
version = "0.1.0"  
edition = "2018" *aqui indica a versão do Rust*  

[dependencies]  
rand = "0.8.4"  

[workspace]  
members = [  
    "first_project",  
    "Another_project",  
    "Third_project",     
]
