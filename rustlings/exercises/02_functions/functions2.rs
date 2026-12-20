// TODO: コロン `:` の後ろに、引数 `num` の足りない型を追加してください。
fn call_me(num:usize){
    for i in 0..num {
        println!("Ring! Call number {}", i + 1);
    }
}

fn main() {
    call_me(3);
}
