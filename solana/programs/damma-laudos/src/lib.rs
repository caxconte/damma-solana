//! DAMMA · Registro de laudos na Solana
//!
//! Cada versão de um laudo vira uma conta própria na rede. A conta guarda só
//! hashes e metadados, nunca o conteúdo analisado (o registro é imutável).
//!
//! Regras do método que este programa garante:
//! - O laudo é indício técnico, nunca acusação (ver `AVISO`).
//! - "Inconclusivo" e "misto" são resultados explícitos e separados.
//! - Reemitir cria uma versão nova, com hash novo; a anterior fica
//!   "Substituído" e nunca é apagada. Não existe instrução para apagar.
//! - O registro prova existência e data do laudo, não autoria do conteúdo.

use anchor_lang::prelude::*;

declare_id!("AHGxMD57J2xMCsVsTBnCLnpGMKhytbYDbvV2GdCdLBuo");

#[program]
pub mod damma_laudos {
    use super::*;

    /// Emite a versão 1 de um laudo.
    pub fn emitir_laudo(ctx: Context<EmitirLaudo>, numero: String, dados: DadosLaudo) -> Result<()> {
        validar_numero(&numero)?;
        validar_dados(&dados)?;

        let agora = Clock::get()?.unix_timestamp;
        let laudo = &mut ctx.accounts.laudo;
        laudo.preencher(
            ctx.accounts.emissor.key(),
            numero,
            1,
            &dados,
            None,
            agora,
            ctx.bumps.laudo,
        );

        emit!(LaudoEmitido {
            laudo: laudo.key(),
            numero: laudo.numero.clone(),
            versao: laudo.versao,
            laudo_hash: laudo.laudo_hash,
            resultado: laudo.resultado,
        });
        Ok(())
    }

    /// Reemite um laudo: cria a versão seguinte e marca a anterior como
    /// "Substituído", ligando uma à outra. Exige hash de laudo novo.
    pub fn reemitir_laudo(ctx: Context<ReemitirLaudo>, dados: DadosLaudo) -> Result<()> {
        validar_dados(&dados)?;

        let anterior = &mut ctx.accounts.anterior;
        require!(anterior.status == StatusLaudo::Emitido, ErroLaudo::JaSubstituido);
        require!(anterior.laudo_hash != dados.laudo_hash, ErroLaudo::HashRepetido);

        let agora = Clock::get()?.unix_timestamp;
        let novo = &mut ctx.accounts.novo;
        novo.preencher(
            anterior.emissor,
            anterior.numero.clone(),
            anterior.versao + 1,
            &dados,
            Some(anterior.key()),
            agora,
            ctx.bumps.novo,
        );

        anterior.status = StatusLaudo::Substituido;
        anterior.sucessor = Some(novo.key());

        emit!(LaudoReemitido {
            anterior: anterior.key(),
            novo: novo.key(),
            numero: novo.numero.clone(),
            versao: novo.versao,
            laudo_hash: novo.laudo_hash,
            resultado: novo.resultado,
        });
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Contas e instruções
// ---------------------------------------------------------------------------

#[derive(Accounts)]
#[instruction(numero: String)]
pub struct EmitirLaudo<'info> {
    #[account(mut)]
    pub emissor: Signer<'info>,
    #[account(
        init,
        payer = emissor,
        space = 8 + Laudo::INIT_SPACE,
        seeds = [LAUDO_SEED, numero.as_bytes(), &1u16.to_le_bytes()],
        bump
    )]
    pub laudo: Account<'info, Laudo>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ReemitirLaudo<'info> {
    #[account(mut)]
    pub emissor: Signer<'info>,
    #[account(
        mut,
        has_one = emissor @ ErroLaudo::EmissorDiferente,
        seeds = [LAUDO_SEED, anterior.numero.as_bytes(), &anterior.versao.to_le_bytes()],
        bump = anterior.bump
    )]
    pub anterior: Account<'info, Laudo>,
    #[account(
        init,
        payer = emissor,
        space = 8 + Laudo::INIT_SPACE,
        seeds = [LAUDO_SEED, anterior.numero.as_bytes(), &(anterior.versao + 1).to_le_bytes()],
        bump
    )]
    pub novo: Account<'info, Laudo>,
    pub system_program: Program<'info, System>,
}

// ---------------------------------------------------------------------------
// Estado
// ---------------------------------------------------------------------------

#[account]
#[derive(InitSpace)]
pub struct Laudo {
    /// Quem emitiu (a chave da DAMMA). A página de verificação confere isso.
    pub emissor: Pubkey,
    /// Número do laudo, por exemplo "L-0005". Igual em todas as versões.
    #[max_len(16)]
    pub numero: String,
    /// Versão, começando em 1.
    pub versao: u16,
    /// SHA-256 do conteúdo analisado (etapa 1.0, custódia).
    pub conteudo_hash: [u8; 32],
    /// SHA-256 do laudo emitido (passo 4).
    pub laudo_hash: [u8; 32],
    /// Resultado consolidado (4.0 Revisão integrada).
    pub resultado: Resultado,
    /// Pacote de análise, por exemplo "Checagem jornalística".
    #[max_len(40)]
    pub pacote: String,
    /// Versão do método, por exemplo "modelo-base-v5".
    #[max_len(24)]
    pub metodo_versao: String,
    /// Data e hora da emissão (Unix, segundos).
    pub emitido_em: i64,
    /// Emitido ou Substituído.
    pub status: StatusLaudo,
    /// Versão anterior, se houver.
    pub anterior: Option<Pubkey>,
    /// Versão que substituiu esta, se houver.
    pub sucessor: Option<Pubkey>,
    pub bump: u8,
}

impl Laudo {
    #[allow(clippy::too_many_arguments)]
    fn preencher(
        &mut self,
        emissor: Pubkey,
        numero: String,
        versao: u16,
        dados: &DadosLaudo,
        anterior: Option<Pubkey>,
        emitido_em: i64,
        bump: u8,
    ) {
        self.emissor = emissor;
        self.numero = numero;
        self.versao = versao;
        self.conteudo_hash = dados.conteudo_hash;
        self.laudo_hash = dados.laudo_hash;
        self.resultado = dados.resultado;
        self.pacote = dados.pacote.clone();
        self.metodo_versao = dados.metodo_versao.clone();
        self.emitido_em = emitido_em;
        self.status = StatusLaudo::Emitido;
        self.anterior = anterior;
        self.sucessor = None;
        self.bump = bump;
    }
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug, InitSpace)]
pub enum Resultado {
    /// Idêntico à origem.
    Integro,
    /// Só diferenças de forma (normalização).
    SoDiferencasDeForma,
    /// Alterado em relação à origem.
    Alterado,
    /// Sinais de geração por IA.
    GeradoPorIa,
    /// Partes humanas e partes geradas por IA. Nunca somado a "gerado por IA".
    Misto,
    /// A evidência não permite concluir.
    Inconclusivo,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug, InitSpace)]
pub enum StatusLaudo {
    Emitido,
    Substituido,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct DadosLaudo {
    pub conteudo_hash: [u8; 32],
    pub laudo_hash: [u8; 32],
    pub resultado: Resultado,
    pub pacote: String,
    pub metodo_versao: String,
}

// ---------------------------------------------------------------------------
// Eventos
// ---------------------------------------------------------------------------

#[event]
pub struct LaudoEmitido {
    pub laudo: Pubkey,
    pub numero: String,
    pub versao: u16,
    pub laudo_hash: [u8; 32],
    pub resultado: Resultado,
}

#[event]
pub struct LaudoReemitido {
    pub anterior: Pubkey,
    pub novo: Pubkey,
    pub numero: String,
    pub versao: u16,
    pub laudo_hash: [u8; 32],
    pub resultado: Resultado,
}

// ---------------------------------------------------------------------------
// Constantes, validação e erros
// ---------------------------------------------------------------------------

#[constant]
pub const LAUDO_SEED: &[u8] = b"laudo";

#[constant]
pub const AVISO: &str = "Laudo DAMMA: indicio tecnico, nunca acusacao. O registro prova existencia e data do laudo, nao autoria do conteudo.";

fn validar_numero(numero: &str) -> Result<()> {
    require!(!numero.is_empty() && numero.len() <= 16, ErroLaudo::NumeroInvalido);
    require!(numero.is_ascii(), ErroLaudo::NumeroInvalido);
    Ok(())
}

fn validar_dados(dados: &DadosLaudo) -> Result<()> {
    require!(dados.conteudo_hash != [0u8; 32], ErroLaudo::HashVazio);
    require!(dados.laudo_hash != [0u8; 32], ErroLaudo::HashVazio);
    require!(dados.pacote.len() <= 40, ErroLaudo::TextoLongo);
    require!(dados.metodo_versao.len() <= 24, ErroLaudo::TextoLongo);
    Ok(())
}

#[error_code]
pub enum ErroLaudo {
    #[msg("Numero do laudo vazio, longo demais (max. 16) ou com caracteres nao ASCII")]
    NumeroInvalido,
    #[msg("Hash vazio: informe o SHA-256 do conteudo e do laudo")]
    HashVazio,
    #[msg("Texto longo demais (pacote max. 40, metodo max. 24)")]
    TextoLongo,
    #[msg("Esta versao ja foi substituida; reemita a partir da versao mais recente")]
    JaSubstituido,
    #[msg("Reemissao exige hash de laudo novo")]
    HashRepetido,
    #[msg("So quem emitiu o laudo pode reemiti-lo")]
    EmissorDiferente,
}
