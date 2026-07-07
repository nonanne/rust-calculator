fn main() -> eframe::Result{
    let native_options = eframe::NativeOptions::default();

    eframe::run_native(
        "Calculator",
        native_options,
        Box::new(|_cc| {
            Ok(Box::new(CalculatorApp {
                title: String::from("Calculator"),
                display: String::from("test"),
            }))
        }),
    )
}

// ここに電卓の状態を入れる
//display に表示している文字
// 現在選択されている演算子
// 計算履歴
struct CalculatorApp{
    title: String,
    display: String,
}

//CalculatorApp 型に、eframe::App という trait の機能を実装する
impl eframe::App for CalculatorApp {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        ui.label("Hello, GUI!");
        ui.label(&self.display);

        if ui.button("1").clicked(){
            self.display.push('1');
        }
    }
}