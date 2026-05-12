use reqwest::Client;
use serde_json::json;

const TELEGRAM_API: &str = "https://api.telegram.org/bot";
const CHANNEL_ID: i64 = -1003891109896;

// ==================== КЛИЕНТ ====================

pub struct Telegram {
    client: Client,
    token: String,
}

impl Telegram {
    pub fn new() -> Self {
        let token = std::env::var("TELEGRAM_BOT_TOKEN")
            .expect("TELEGRAM_BOT_TOKEN не задан в .env");

        Telegram {
            client: Client::new(),
            token,
        }
    }

    // Базовая отправка сообщения в любой чат/канал
    async fn send(&self, chat_id: i64, text: &str) -> Result<(), String> {
        let url = format!("{}{}/sendMessage", TELEGRAM_API, self.token);

        self.client
            .post(&url)
            .json(&json!({
                "chat_id": chat_id,
                "text": text,
                "parse_mode": "HTML"
            }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        Ok(())
    }
}

// ==================== ЛИЧНЫЕ УВЕДОМЛЕНИЯ ====================

impl Telegram {

    // Новый кошелёк создан
    pub async fn notify_wallet_created(
        &self,
        telegram_id: i64,
        wallet_address: &str,
        seed_phrase: &str,
    ) -> Result<(), String> {
        let text = format!(
            "🐱 <b>Welcome to MewChain!</b>nn
             💼 Your wallet has been createdn
             📬 Address: <code>{}</code>nn
             🔑 <b>Seed phrase (save it in a safe place!):</b>n
             <code>{}</code>nn
             ⚠️ Do not share your seed phrase with anyone!",
            wallet_address, seed_phrase
        );

        self.send(telegram_id, &text).await
    }

    // Получен ADS за просмотр рекламы
    pub async fn notify_ads_received(
        &self,
        telegram_id: i64,
        ads_amount: f64,
        new_ads_balance: f64,
    ) -> Result<(), String> {
        let text = format!(
            "📺 <b>Ad watched!</b>nn
             ✅ Earned: <b>{} ADS</b>n
             💰 ADS Balance: <b>{:.4}</b>",
            ads_amount, new_ads_balance
        );

        self.send(telegram_id, &text).await
    }

    // Обмен ADS → MEW
    pub async fn notify_swap(
        &self,
        telegram_id: i64,
        ads_spent: f64,
        mew_received: f64,
        new_mew_balance: f64,
    ) -> Result<(), String> {
        let text = format!(
            "🔄 <b>Exchange completed!</b>nn
             📤 Spent: <b>{} ADS</b>n
             📥 Received: <b>{:.6} MEW</b>n
             💰 MEW Balance: <b>{:.6}</b>",
            ads_spent, mew_received, new_mew_balance
        );


        self.send(telegram_id, &text).await
    }

    // Получен входящий перевод MEW
    pub async fn notify_incoming_transfer(
        &self,
        telegram_id: i64,
        from_address: &str,
        amount: f64,
        new_balance: f64,
    ) -> Result<(), String> {
        let text = format!(
            "📨 <b>Incoming transfer!</b>nn
             📬 From: <code>{}</code>n
             💸 Amount: <b>{:.6} MEW</b>n
             💰 MEW Balance: <b>{:.6}</b>",
            from_address, amount, new_balance
        );


        self.send(telegram_id, &text).await
    }

    // Исходящий перевод подтверждён
    pub async fn notify_outgoing_transfer(
        &self,
        telegram_id: i64,
        to_address: &str,
        amount: f64,
        new_balance: f64,
    ) -> Result<(), String> {
        let text = format!(
            "📤 <b>Перевод отправлен!</b>\n\n\
             📬 Кому: <code>{}</code>\n\
             💸 Сумма: <b>{:.6} MEW</b>\n\
             💰 Баланс MEW: <b>{:.6}</b>",
            to_address, amount, new_balance
        );

        self.send(telegram_id, &text).await
    }

    // Токен создан
    pub async fn notify_token_created(
        &self,
        telegram_id: i64,
        token_name: &str,
        symbol: &str,
        total_supply: f64,
    ) -> Result<(), String> {
        let text = format!(
            "🪙 <b>Токен создан!</b>\n\n\
             📛 Название: <b>{}</b>\n\
             🔤 Символ: <b>{}</b>\n\
             📊 Всего монет: <b>{:.0}</b>",
            token_name, symbol, total_supply
        );

        self.send(telegram_id, &text).await
    }
}

// ==================== КАНАЛ БЛОКЧЕЙНА ====================

impl Telegram {

    // Новый кошелёк (в канал)
    pub async fn channel_wallet_created(
        &self,
        wallet_address: &str,
        total_wallets: i64,
    ) -> Result<(), String> {
        let text = format!(
            "👛 <b>Новый кошелёк</b>\n\n\
             📬 Адрес: <code>{}</code>\n\
             👥 Всего кошельков: <b>{}</b>",
            wallet_address, total_wallets
        );

        self.send(CHANNEL_ID, &text).await
    }

    // Перевод MEW (в канал)
    pub async fn channel_transfer(
        &self,
        from: &str,
        to: &str,
        amount: f64,
        total_mew_supply: f64,
    ) -> Result<(), String> {
        let text = format!(
            "💸 <b>Перевод MEW</b>\n\n\
             📤 От: <code>{}</code>\n\
             📥 Кому: <code>{}</code>\n\
             💰 Сумма: <b>{:.6} MEW</b>\n\
             🌐 Всего в блокчейне: <b>{:.2} MEW</b>",
            from, to, amount, total_mew_supply
        );

        self.send(CHANNEL_ID, &text).await
    }

    // Обмен ADS → MEW (в канал)
    pub async fn channel_swap(
        &self,
        wallet_address: &str,
        ads_spent: f64,
        mew_received: f64,
    ) -> Result<(), String> {
        let text = format!(
            "🔄 <b>Обмен ADS → MEW</b>\n\n\
             👛 Кошелёк: <code>{}</code>\n\
             📤 ADS: <b>{}</b>\n\
             📥 MEW: <b>{:.6}</b>",
            wallet_address, ads_spent, mew_received
        );

        self.send(CHANNEL_ID, &text).await
    }

    // Новый токен (в канал)
    pub async fn channel_token_created(
        &self,
        token_name: &str,
        symbol: &str,
        total_supply: f64,
        creator_address: &str,
    ) -> Result<(), String> {
        let text = format!(
            "🪙 <b>Новый токен в MewChain!</b>\n\n\
             📛 Название: <b>{}</b>\n\
             🔤 Символ: <b>${}</b>\n\
             📊 Supply: <b>{:.0}</b>\n\
             👛 Создатель: <code>{}</code>",
            token_name, symbol, total_supply, creator_address
        );

        self.send(CHANNEL_ID, &text).await
    }

    // Сделка с токеном (в канал)
    pub async fn channel_token_trade(
        &self,
        symbol: &str,
        buyer_address: &str,
        amount: f64,
        price_mew: f64,
        trade_type: &str, // "BUY" или "SELL"
    ) -> Result<(), String> {
        let emoji = if trade_type == "BUY" { "🟢" } else { "🔴" };

        let text = format!(
            "{} <b>{} ${}</b>\n\n\
             👛 Кошелёк: <code>{}</code>\n\
             📊 Количество: <b>{:.2}</b>\n\
             💰 Цена: <b>{:.6} MEW</b>",
            emoji, trade_type, symbol,
            buyer_address, amount, price_mew
        );

        self.send(CHANNEL_ID, &text).await
    }
}