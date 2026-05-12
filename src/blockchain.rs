
Copy

use sha2::{Sha256, Digest};
use chrono::Utc;
 
// ==================== КОШЕЛЁК ====================
 
#[derive(Debug)]
pub struct Wallet {
    pub address: String,   // уникальный адрес кошелька
    pub mew_balance: f64,  // баланс MEW
    pub ads_balance: f64,  // баланс ADS
    pub created_at: i64,   // unix timestamp
}
 
impl Wallet {
    pub fn new(user_id: u64) -> Self {
        let address = generate_address(user_id);
 
        Wallet {
            address,
            mew_balance: 0.0,
            ads_balance: 0.0,
            created_at: Utc::now().timestamp(),
        }
    }
}
 
// Генерация адреса кошелька на основе user_id из Telegram
fn generate_address(user_id: u64) -> String {
    let mut hasher = Sha256::new();
    hasher.update(user_id.to_string().as_bytes());
    let result = hasher.finalize();
    format!("MEW{}", &hex::encode(result)[..32].to_uppercase())
}
 