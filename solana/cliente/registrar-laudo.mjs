// DAMMA · Registra um laudo no programa damma-laudos (devnet).
//
// Uso:
//   node registrar-laudo.mjs <caminho-da-carteira.json> <caminho-do-idl.json> <numero> <arquivo-do-conteudo> <arquivo-do-laudo> <resultado>
//
// resultado: integro | so-forma | alterado | gerado-por-ia | misto | inconclusivo
// Na rede vai só o SHA-256 do conteúdo e do laudo, nunca o texto.

import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import {
  Connection, Keypair, PublicKey, SystemProgram, Transaction,
  TransactionInstruction, sendAndConfirmTransaction, clusterApiUrl,
} from "@solana/web3.js";

const [carteiraPath, idlPath, numero, conteudoPath, laudoPath, resultadoNome] = process.argv.slice(2);
if (!resultadoNome) {
  console.error("Uso: node registrar-laudo.mjs <carteira.json> <idl.json> <numero> <conteudo> <laudo> <resultado>");
  process.exit(1);
}

const RESULTADOS = ["integro", "so-forma", "alterado", "gerado-por-ia", "misto", "inconclusivo"];
const resultado = RESULTADOS.indexOf(resultadoNome);
if (resultado < 0) throw new Error("resultado inválido: " + resultadoNome);

const idl = JSON.parse(readFileSync(idlPath, "utf8"));
const programId = new PublicKey(idl.address);
const ix = idl.instructions.find((i) => i.name === "emitir_laudo");
const discriminador = Buffer.from(ix.discriminator);

const emissor = Keypair.fromSecretKey(Uint8Array.from(JSON.parse(readFileSync(carteiraPath, "utf8"))));
const sha256 = (buf) => createHash("sha256").update(buf).digest();
const conteudoHash = sha256(readFileSync(conteudoPath));
const laudoHash = sha256(readFileSync(laudoPath));

// Borsh
const str = (s) => { const b = Buffer.from(s, "utf8"); const n = Buffer.alloc(4); n.writeUInt32LE(b.length); return Buffer.concat([n, b]); };
const dados = Buffer.concat([
  discriminador,
  str(numero),
  conteudoHash,
  laudoHash,
  Buffer.from([resultado]),
  str("Checagem jornalistica"),
  str("jornalistico-v2"),
]);

const versao = Buffer.alloc(2); versao.writeUInt16LE(1);
const [laudo] = PublicKey.findProgramAddressSync([Buffer.from("laudo"), Buffer.from(numero), versao], programId);

const conexao = new Connection(clusterApiUrl("devnet"), "confirmed");
const tx = new Transaction().add(new TransactionInstruction({
  programId,
  keys: [
    { pubkey: emissor.publicKey, isSigner: true, isWritable: true },
    { pubkey: laudo, isSigner: false, isWritable: true },
    { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
  ],
  data: dados,
}));

const assinatura = await sendAndConfirmTransaction(conexao, tx, [emissor]);
const conta = await conexao.getAccountInfo(laudo);

console.log(JSON.stringify({
  programa: programId.toBase58(),
  laudo: laudo.toBase58(),
  numero,
  versao: 1,
  resultado: resultadoNome,
  conteudo_sha256: conteudoHash.toString("hex"),
  laudo_sha256: laudoHash.toString("hex"),
  emissor: emissor.publicKey.toBase58(),
  bytes_na_conta: conta?.data.length,
  transacao: assinatura,
  explorer_transacao: `https://explorer.solana.com/tx/${assinatura}?cluster=devnet`,
  explorer_laudo: `https://explorer.solana.com/address/${laudo.toBase58()}?cluster=devnet`,
}, null, 2));
