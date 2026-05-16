use std::collections::HashMap;

use async_trait::async_trait;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::domain::payment::Payment;

#[async_trait]
pub trait IdempotencyStore: Send + Sync {
    async fn get(&self, key: &str) -> Option<Payment>;
    async fn put(&self, key: String, payment: Payment);
    async fn find_payment(&self, payment_id: Uuid) -> Option<Payment>;
}

#[derive(Default)]
pub struct InMemoryIdempotencyStore {
    by_key: RwLock<HashMap<String, Payment>>,
}

#[async_trait]
impl IdempotencyStore for InMemoryIdempotencyStore {
    async fn get(&self, key: &str) -> Option<Payment> {
        self.by_key.read().await.get(key).cloned()
    }

    async fn put(&self, key: String, payment: Payment) {
        self.by_key.write().await.insert(key, payment);
    }

    async fn find_payment(&self, payment_id: Uuid) -> Option<Payment> {
        self.by_key
            .read()
            .await
            .values()
            .find(|payment| payment.payment_id == payment_id)
            .cloned()
    }
}
