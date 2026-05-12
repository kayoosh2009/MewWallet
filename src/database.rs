use reqwest::{Client, header};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use chrono::{DateTime, Utc};

// ==================== ПОДКЛЮЧЕНИЕ ====================

pub struct Database {
    pub client: Client,
    pub url: String,     // SUPABASE_URL
    pub key: String,     // SUPABASE_KEY (service_role)
}

impl Database {
    pub fn connect() -> Self {
        let url = std::env::var("SUPABASE_URL")
            .expect("SUPABASE_URL не задан в .env");
        let key = std::env::var("SUPABASE_KEY")
            .expect("SUPABASE_KEY не задан в .env");

        let client = Client::new();

        tracing::info!("Database клиент создан");

        Database { client, url, key }
    }

    // Заголовки для каждого запроса
    fn headers(&self) -> header::HeaderMap {
        let mut headers = header::HeaderMap::new();
        headers.insert("apikey", self.key.parse().unwrap());
        headers.insert(
            header::AUTHORIZATION,
            format!("Bearer {}", self.key).parse().unwrap(),
        );
        headers.insert(header::CONTENT_TYPE, "application/json".parse().unwrap());
        headers.insert("Prefer", "return=representation".parse().unwrap());
        headers
    }
}

// ==================== СТРУКТУРЫ ====================

// Юзер / кошелёк
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct User {
    pub telegram_id: i64,
    pub wallet_address: String,   // MEW + 32 символа хэша
    pub seed_phrase: String,      // 12 слов через пробел
    pub balances: Value,          // {"MEW": 0.0, "ADS": 0.0, "TOKEN_XYZ": 100.0, ...}
    pub created_at: Option<DateTime<Utc>>,
}

// Токен созданный пользователем
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Token {
    pub symbol: String,           // тикер токена, например "CAT"
    pub name: String,             // полное имя, например "CatCoin"
    pub image_url: String,        // ссылка на фото токена
    pub total_supply: f64,        // всего монет выпущено
    pub price_mew: f64,           // стоимость в MEW
    pub holders_count: i64,       // количество держателей
    pub creator_address: String,  // адрес кошелька создателя
    pub volume_24h: f64,          // объём торгов за 24 часа в MEW
    pub chart_data: Value,        // [{time, price, volume}, ...]
    pub created_at: Option<DateTime<Utc>>,
}

// Точка на графике (хранится внутри chart_data)
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChartPoint {
    pub time: i64,    // unix timestamp
    pub price: f64,   // цена в MEW в этот момент
    pub volume: f64,  // объём сделок за этот период
}

// Общая статистика блокчейна
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChainStats {
    pub id: i32,
    pub total_mew_supply: f64,   // сколько всего MEW в блокчейне
    pub total_wallets: i64,      // количество кошельков
    pub updated_at: Option<DateTime<Utc>>,
}

// ==================== МЕТОДЫ: ЮЗЕРЫ ====================

impl Database {

    // Создать нового юзера
    pub async fn create_user(
        &self,
        telegram_id: i64,
        wallet_address: &str,
        seed_phrase: &str,
    ) -> Result<User, String> {
        let body = json!({
            "telegram_id": telegram_id,
            "wallet_address": wallet_address,
            "seed_phrase": seed_phrase,
            "balances": { "MEW": 0.0, "ADS": 0.0 }
        });

        let res = self.client
            .post(format!("{}/rest/v1/users", self.url))
            .headers(self.headers())
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let mut users: Vec<User> = res.json().await.map_err(|e| e.to_string())?;

        self.increment_wallet_count().await?;

        users.pop().ok_or("Юзер не создан".to_string())
    }

    // Получить юзера по telegram_id
    pub async fn get_user(&self, telegram_id: i64) -> Result<Option<User>, String> {
        let res = self.client
            .get(format!("{}/rest/v1/users", self.url))
            .headers(self.headers())
            .query(&[("telegram_id", format!("eq.{}", telegram_id))])
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let mut users: Vec<User> = res.json().await.map_err(|e| e.to_string())?;

        Ok(users.pop())
    }

    // Обновить балансы юзера
    pub async fn update_balance(
        &self,
        wallet_address: &str,
        balances: &Value,
    ) -> Result<(), String> {
        let body = json!({ "balances": balances });

        self.client
            .patch(format!("{}/rest/v1/users", self.url))
            .headers(self.headers())
            .query(&[("wallet_address", format!("eq.{}", wallet_address))])
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        Ok(())
    }
}

// ==================== МЕТОДЫ: ТОКЕНЫ ====================

impl Database {

    // Создать новый токен
    pub async fn create_token(
        &self,
        symbol: &str,
        name: &str,
        image_url: &str,
        total_supply: f64,
        price_mew: f64,
        creator_address: &str,
    ) -> Result<Token, String> {
        let body = json!({
            "symbol": symbol,
            "name": name,
            "image_url": image_url,
            "total_supply": total_supply,
            "price_mew": price_mew,
            "creator_address": creator_address,
            "chart_data": []
        });

        let res = self.client
            .post(format!("{}/rest/v1/tokens", self.url))
            .headers(self.headers())
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let mut tokens: Vec<Token> = res.json().await.map_err(|e| e.to_string())?;

        tokens.pop().ok_or("Токен не создан".to_string())
    }

    // Получить токен по символу
    pub async fn get_token(&self, symbol: &str) -> Result<Option<Token>, String> {
        let res = self.client
            .get(format!("{}/rest/v1/tokens", self.url))
            .headers(self.headers())
            .query(&[("symbol", format!("eq.{}", symbol))])
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let mut tokens: Vec<Token> = res.json().await.map_err(|e| e.to_string())?;

        Ok(tokens.pop())
    }

    // Добавить точку на график и обновить цену + объём
    pub async fn update_token_chart(
        &self,
        symbol: &str,
        point: &ChartPoint,
        new_price: f64,
    ) -> Result<(), String> {
        // Сначала получаем текущий chart_data
        let token = self.get_token(symbol).await?
            .ok_or("Токен не найден")?;

        let mut chart = token.chart_data.as_array()
            .cloned()
            .unwrap_or_default();

        chart.push(json!(point));

        let body = json!({
            "chart_data": chart,
            "price_mew": new_price,
            "volume_24h": token.volume_24h + point.volume
        });

        self.client
            .patch(format!("{}/rest/v1/tokens", self.url))
            .headers(self.headers())
            .query(&[("symbol", format!("eq.{}", symbol))])
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        Ok(())
    }

    // Обновить количество держателей
    pub async fn set_token_holders(&self, symbol: &str, holders: i64) -> Result<(), String> {
        let body = json!({ "holders_count": holders });

        self.client
            .patch(format!("{}/rest/v1/tokens", self.url))
            .headers(self.headers())
            .query(&[("symbol", format!("eq.{}", symbol))])
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        Ok(())
    }
}

// ==================== МЕТОДЫ: СТАТИСТИКА ====================

impl Database {

    // Получить общую статистику блокчейна
    pub async fn get_chain_stats(&self) -> Result<ChainStats, String> {
        let res = self.client
            .get(format!("{}/rest/v1/chain_stats", self.url))
            .headers(self.headers())
            .query(&[("id", "eq.1")])
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let mut stats: Vec<ChainStats> = res.json().await.map_err(|e| e.to_string())?;

        stats.pop().ok_or("chain_stats не найден".to_string())
    }

    // Добавить MEW к общему supply
    pub async fn add_mew_supply(&self, amount: f64) -> Result<(), String> {
        let stats = self.get_chain_stats().await?;
        let body = json!({
            "total_mew_supply": stats.total_mew_supply + amount,
            "updated_at": Utc::now()
        });

        self.client
            .patch(format!("{}/rest/v1/chain_stats", self.url))
            .headers(self.headers())
            .query(&[("id", "eq.1")])
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        Ok(())
    }

    // Увеличить счётчик кошельков
    async fn increment_wallet_count(&self) -> Result<(), String> {
        let stats = self.get_chain_stats().await?;
        let body = json!({
            "total_wallets": stats.total_wallets + 1,
            "updated_at": Utc::now()
        });

        self.client
            .patch(format!("{}/rest/v1/chain_stats", self.url))
            .headers(self.headers())
            .query(&[("id", "eq.1")])
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        Ok(())
    }
}