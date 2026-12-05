/// Mesma soma com iterador (duplicação semântica com `b.rs`, P13).
pub fn sum_even_iter(valores: &[i32]) -> i32 {
    valores.iter().filter(|v| *v % 2 == 0).sum()
}
