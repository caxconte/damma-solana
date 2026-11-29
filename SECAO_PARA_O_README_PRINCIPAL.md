## Registro na Solana

Cada laudo pode ser registrado na Solana pelo programa `damma-laudos` (Rust, Anchor), na pasta [`solana/`](solana/).

| Rede | Program ID |
| --- | --- |
| Devnet | `AHGxMD57J2xMCsVsTBnCLnpGMKhytbYDbvV2GdCdLBuo` |

[Ver no Solana Explorer](https://explorer.solana.com/address/AHGxMD57J2xMCsVsTBnCLnpGMKhytbYDbvV2GdCdLBuo?cluster=devnet)

Na rede vai só o SHA-256 do conteúdo e do laudo, o resultado e a versão do método, nunca o texto. Reemitir um laudo cria uma versão nova ligada à anterior, que fica como "Substituído" e não é apagada. Qualquer pessoa confere o registro sem precisar confiar na DAMMA.

O registro prova existência e data do laudo, não a verdade do conteúdo.
