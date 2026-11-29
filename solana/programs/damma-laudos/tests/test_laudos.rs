//! Testes do registro de laudos, rodando numa Solana simulada (LiteSVM).

use {
    anchor_lang::{
        prelude::Pubkey,
        solana_program::{instruction::Instruction, system_program},
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    damma_laudos::{DadosLaudo, Laudo, Resultado, StatusLaudo, LAUDO_SEED},
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

// ---------------------------------------------------------------------------
// Ajudantes
// ---------------------------------------------------------------------------

fn iniciar() -> (LiteSVM, Keypair) {
    let mut svm = LiteSVM::new();
    let bytes = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/damma_laudos.so"
    ));
    svm.add_program(damma_laudos::id(), bytes).unwrap();
    let damma = Keypair::new();
    svm.airdrop(&damma.pubkey(), 10_000_000_000).unwrap();
    (svm, damma)
}

fn endereco_laudo(numero: &str, versao: u16) -> Pubkey {
    Pubkey::find_program_address(
        &[LAUDO_SEED, numero.as_bytes(), &versao.to_le_bytes()],
        &damma_laudos::id(),
    )
    .0
}

fn dados(laudo_hash_byte: u8, resultado: Resultado) -> DadosLaudo {
    DadosLaudo {
        conteudo_hash: [7u8; 32],
        laudo_hash: [laudo_hash_byte; 32],
        resultado,
        pacote: "Checagem jornalistica".to_string(),
        metodo_versao: "modelo-base-v5".to_string(),
    }
}

fn enviar(svm: &mut LiteSVM, assinante: &Keypair, ix: Instruction) -> Result<(), String> {
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&assinante.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[assinante]).unwrap();
    svm.send_transaction(tx).map(|_| ()).map_err(|e| format!("{:?}", e.meta.logs))
}

fn emitir(svm: &mut LiteSVM, emissor: &Keypair, numero: &str, d: DadosLaudo) -> Result<(), String> {
    let ix = Instruction::new_with_bytes(
        damma_laudos::id(),
        &damma_laudos::instruction::EmitirLaudo { numero: numero.to_string(), dados: d }.data(),
        damma_laudos::accounts::EmitirLaudo {
            emissor: emissor.pubkey(),
            laudo: endereco_laudo(numero, 1),
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );
    enviar(svm, emissor, ix)
}

fn reemitir(
    svm: &mut LiteSVM,
    emissor: &Keypair,
    numero: &str,
    versao_anterior: u16,
    d: DadosLaudo,
) -> Result<(), String> {
    let ix = Instruction::new_with_bytes(
        damma_laudos::id(),
        &damma_laudos::instruction::ReemitirLaudo { dados: d }.data(),
        damma_laudos::accounts::ReemitirLaudo {
            emissor: emissor.pubkey(),
            anterior: endereco_laudo(numero, versao_anterior),
            novo: endereco_laudo(numero, versao_anterior + 1),
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );
    enviar(svm, emissor, ix)
}

fn ler(svm: &LiteSVM, numero: &str, versao: u16) -> Laudo {
    let conta = svm.get_account(&endereco_laudo(numero, versao)).unwrap();
    let mut data: &[u8] = &conta.data;
    Laudo::try_deserialize(&mut data).unwrap()
}

// ---------------------------------------------------------------------------
// Testes
// ---------------------------------------------------------------------------

#[test]
fn emite_laudo_versao_1() {
    let (mut svm, damma) = iniciar();
    emitir(&mut svm, &damma, "L-0001", dados(1, Resultado::Alterado)).unwrap();

    let laudo = ler(&svm, "L-0001", 1);
    assert_eq!(laudo.emissor, damma.pubkey());
    assert_eq!(laudo.numero, "L-0001");
    assert_eq!(laudo.versao, 1);
    assert_eq!(laudo.conteudo_hash, [7u8; 32]);
    assert_eq!(laudo.laudo_hash, [1u8; 32]);
    assert_eq!(laudo.resultado, Resultado::Alterado);
    assert_eq!(laudo.status, StatusLaudo::Emitido);
    assert_eq!(laudo.anterior, None);
    assert_eq!(laudo.sucessor, None);
}

#[test]
fn inconclusivo_e_resultado_explicito() {
    let (mut svm, damma) = iniciar();
    emitir(&mut svm, &damma, "L-0002", dados(2, Resultado::Inconclusivo)).unwrap();
    assert_eq!(ler(&svm, "L-0002", 1).resultado, Resultado::Inconclusivo);
}

#[test]
fn reemissao_encadeia_e_preserva_a_anterior() {
    let (mut svm, damma) = iniciar();
    emitir(&mut svm, &damma, "L-0003", dados(1, Resultado::Inconclusivo)).unwrap();
    reemitir(&mut svm, &damma, "L-0003", 1, dados(2, Resultado::Alterado)).unwrap();

    let v1 = ler(&svm, "L-0003", 1);
    let v2 = ler(&svm, "L-0003", 2);

    // A anterior continua existindo, marcada como substituida.
    assert_eq!(v1.status, StatusLaudo::Substituido);
    assert_eq!(v1.laudo_hash, [1u8; 32]);
    assert_eq!(v1.resultado, Resultado::Inconclusivo);
    assert_eq!(v1.sucessor, Some(endereco_laudo("L-0003", 2)));

    // A nova aponta para a anterior.
    assert_eq!(v2.status, StatusLaudo::Emitido);
    assert_eq!(v2.versao, 2);
    assert_eq!(v2.numero, "L-0003");
    assert_eq!(v2.laudo_hash, [2u8; 32]);
    assert_eq!(v2.anterior, Some(endereco_laudo("L-0003", 1)));
}

#[test]
fn nao_reemite_versao_ja_substituida() {
    let (mut svm, damma) = iniciar();
    emitir(&mut svm, &damma, "L-0004", dados(1, Resultado::Integro)).unwrap();
    reemitir(&mut svm, &damma, "L-0004", 1, dados(2, Resultado::Integro)).unwrap();
    // Tentar reemitir de novo a partir da v1 falha (a v2 ja existe e a v1 esta substituida).
    assert!(reemitir(&mut svm, &damma, "L-0004", 1, dados(3, Resultado::Integro)).is_err());
    // A partir da v2 funciona.
    reemitir(&mut svm, &damma, "L-0004", 2, dados(3, Resultado::Integro)).unwrap();
    assert_eq!(ler(&svm, "L-0004", 3).versao, 3);
}

#[test]
fn reemissao_exige_hash_novo() {
    let (mut svm, damma) = iniciar();
    emitir(&mut svm, &damma, "L-0005", dados(1, Resultado::Integro)).unwrap();
    let erro = reemitir(&mut svm, &damma, "L-0005", 1, dados(1, Resultado::Alterado)).unwrap_err();
    assert!(erro.contains("HashRepetido"), "{erro}");
    assert_eq!(ler(&svm, "L-0005", 1).status, StatusLaudo::Emitido);
}

#[test]
fn so_o_emissor_reemite() {
    let (mut svm, damma) = iniciar();
    emitir(&mut svm, &damma, "L-0006", dados(1, Resultado::Integro)).unwrap();

    let outra = Keypair::new();
    svm.airdrop(&outra.pubkey(), 1_000_000_000).unwrap();
    let erro = reemitir(&mut svm, &outra, "L-0006", 1, dados(2, Resultado::Alterado)).unwrap_err();
    assert!(erro.contains("EmissorDiferente"), "{erro}");
}

#[test]
fn nao_emite_o_mesmo_numero_duas_vezes() {
    let (mut svm, damma) = iniciar();
    emitir(&mut svm, &damma, "L-0007", dados(1, Resultado::Integro)).unwrap();
    svm.expire_blockhash();
    assert!(emitir(&mut svm, &damma, "L-0007", dados(2, Resultado::Integro)).is_err());
}

#[test]
fn rejeita_numero_vazio_e_hash_vazio() {
    let (mut svm, damma) = iniciar();
    let erro = emitir(&mut svm, &damma, "", dados(1, Resultado::Integro)).unwrap_err();
    assert!(erro.contains("NumeroInvalido"), "{erro}");

    let mut sem_hash = dados(1, Resultado::Integro);
    sem_hash.conteudo_hash = [0u8; 32];
    let erro = emitir(&mut svm, &damma, "L-0008", sem_hash).unwrap_err();
    assert!(erro.contains("HashVazio"), "{erro}");
}
