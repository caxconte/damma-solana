# DAMMA · Registro de laudos na Solana

Programa em Rust (Anchor 1.2) que registra cada laudo da DAMMA na Solana. É o passo 5 da metodologia: o registro do laudo.

## Endereço

| Rede | Program ID |
| --- | --- |
| Devnet | `AHGxMD57J2xMCsVsTBnCLnpGMKhytbYDbvV2GdCdLBuo` |

[Ver no Solana Explorer](https://explorer.solana.com/address/AHGxMD57J2xMCsVsTBnCLnpGMKhytbYDbvV2GdCdLBuo?cluster=devnet)

Laudo de demonstração (dados fictícios) registrado na devnet: `L-DEMO-0001`, conta [`83JudAMhEMrKE9KNBEPTTVWUu3DQz5x79cgNjnar8kLD`](https://explorer.solana.com/address/83JudAMhEMrKE9KNBEPTTVWUu3DQz5x79cgNjnar8kLD?cluster=devnet).

## O que o programa faz

Cada versão de um laudo vira uma conta própria, no endereço derivado de `["laudo", número, versão]`.

| Instrução | O que faz |
| --- | --- |
| `emitir_laudo` | Cria a versão 1 de um laudo |
| `reemitir_laudo` | Cria a versão seguinte e marca a anterior como "Substituído", ligando uma à outra |

Não existe instrução para apagar.

Cada conta guarda: emissor, número, versão, SHA-256 do conteúdo analisado, SHA-256 do laudo, resultado, pacote de análise, versão do método, data, status e os links para a versão anterior e a seguinte.

Resultados possíveis: íntegro, só diferenças de forma, alterado, gerado por IA, misto, inconclusivo.

## Regras da metodologia garantidas pelo programa

- Na rede vai só hash, nunca o conteúdo analisado (o registro é imutável).
- "Inconclusivo" e "misto" são resultados explícitos e separados de "gerado por IA".
- Reemissão exige hash de laudo novo; a versão anterior continua existindo.
- Só quem emitiu pode reemitir.
- O registro prova existência e data do laudo, não autoria do conteúdo nem a verdade do que ele diz. O laudo é indício técnico, nunca acusação.

## Testes

8 testes em Rust com LiteSVM (emissão, reemissão encadeada, hash repetido, emissor diferente, número repetido, validação):

```bash
anchor build
cargo test
```

## Registrar um laudo (cliente Node)

```bash
cd cliente
npm install @solana/web3.js@1
node registrar-laudo.mjs <carteira.json> ../idl/damma_laudos.json <numero> <conteudo> <laudo.json> <resultado>
```

`resultado`: `integro`, `so-forma`, `alterado`, `gerado-por-ia`, `misto` ou `inconclusivo`.

## Licença

GNU Affero General Public License v3.0 (arquivo `LICENSE` na raiz). A marca e o logotipo DAMMA não estão incluídos na licença do código.

## Projeto relacionado

Site e análise de notícias que geram os laudos: https://github.com/caxconte/damma-mvp (instância publicada: https://damma-mvp.vercel.app).

