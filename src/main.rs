fn main() {
  let coins = 17;
  let players = 5;
  let each = coins / players;
  let left = coins % players;  
  println!("Each player gets {} coins.", each);
  println!("Coins left: {}", left);
  println!("Any coins left? {}", left > 0);
}
