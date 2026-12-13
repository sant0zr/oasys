use oasys_core::EditorBuffer;

fn main() {
    let editor = EditorBuffer::new("Welcome to Oasys!");

    println!("{}", editor.as_string());
}
