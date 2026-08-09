use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Ativo {
    pub id: usize,
    pub nome: String,
    pub tipo: String,
    pub quantidade: f64,
    pub preco_compra: f64,
}

#[derive(Debug, Deserialize)]
pub struct CriarAtivoInput {
    pub nome: String,
    pub tipo: String,
    pub quantidade: f64,
    pub preco_compra: f64,
}

#[derive(Debug, Serialize)]
pub struct ResumoCarteira {
    pub total_investido: f64,
    pub total_ativos: usize,
}

type AppState = Arc<Mutex<Vec<Ativo>>>;

#[tokio::main]
async fn main() {
    let state: AppState = Arc::new(Mutex::new(Vec::new()));

    let app = Router::new()
        .route("/investimentos", get(listar_ativos))
        .route("/investimentos", post(criar_ativo))
        .route("/investimentos/resumo", get(obter_resumo))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Servidor rodando em http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn listar_ativos(State(state): State<AppState>) -> Json<Vec<Ativo>> {
    let ativos = state.lock().unwrap();
    Json(ativos.clone())
}

async fn criar_ativo(
    State(state): State<AppState>,
    Json(payload): Json<CriarAtivoInput>,
) -> Result<(StatusCode, Json<Ativo>), (StatusCode, &'static str)> {
    // Validação de entrada
    if payload.quantidade <= 0.0 || payload.preco_compra <= 0.0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Quantidade e preco de compra devem ser maiores que zero.",
        ));
    }

    if payload.nome.trim().is_empty() || payload.tipo.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Nome e tipo nao podem estar vazios.",
        ));
    }

    let mut ativos = state.lock().unwrap();
    let novo_ativo = Ativo {
        id: ativos.len() + 1,
        nome: payload.nome,
        tipo: payload.tipo,
        quantidade: payload.quantidade,
        preco_compra: payload.preco_compra,
    };

    ativos.push(novo_ativo.clone());
    Ok((StatusCode::CREATED, Json(novo_ativo)))
}

async fn obter_resumo(State(state): State<AppState>) -> Json<ResumoCarteira> {
    let ativos = state.lock().unwrap();
    
    let total_investido: f64 = ativos
        .iter()
        .map(|ativo| ativo.quantidade * ativo.preco_compra)
        .sum();

    Json(ResumoCarteira {
        total_investido,
        total_ativos: ativos.len(),
    })
}
