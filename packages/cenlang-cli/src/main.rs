mod cendl;
use tree_sitter::Parser;
use crate::cendl::DocParser;
use std::env;
use std::process;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Collect command-line arguments
    let args: Vec<String> = env::args().collect();

    // Check if a file path was provided (args[0] is the binary name)
    if args.len() < 2 {
        println!("Usage: cargo run -- <file_path>");
        process::exit(1);
    }

    let file_path = &args[1];

    let mut parser = Parser::new();
    let lang = tree_sitter_cendl::LANGUAGE;
    parser.set_language(&lang.into())?;

    // Read the file provided in the argument
    let source_code = std::fs::read_to_string(file_path)?;
    
    let tree = parser.parse(&source_code, None)
        .ok_or("Failed to parse source code")?;

    let doc_parser = DocParser::new(&source_code);
    let my_data = doc_parser.parse(tree.root_node());

    println!("{:#?}", my_data);
    Ok(())
}