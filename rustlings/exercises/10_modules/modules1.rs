// TODO: プライベート関数を呼び出していることによるコンパイルエラーを直してください。
mod sausage_factory {
    // このモジュールの外からは誰にも見せないこと！
    fn get_secret_recipe() -> String {
        String::from("Ginger")
    }

    fn make_sausage() {
        get_secret_recipe();
        println!("sausage!");
    }
}

fn main() {
    sausage_factory::make_sausage();
}
