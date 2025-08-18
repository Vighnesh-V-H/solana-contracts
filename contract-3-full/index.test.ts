import {
  Connection,
  Keypair,
  PublicKey,
  Transaction,
  TransactionInstruction,
  sendAndConfirmTransaction,
  SystemProgram,
  LAMPORTS_PER_SOL,
} from "@solana/web3.js";
import bs58 from "bs58";
import * as borsh from "borsh";
import { test, expect } from "bun:test";
import { SWITCHSIZE } from "./borsh";

const connection = new Connection("https://api.devnet.solana.com");

const secret = bs58.decode(process.env.SECRET_KEY!);
const ownerAddress = Keypair.fromSecretKey(secret);

console.log(ownerAddress.publicKey.toBase58());
const dataAddress = Keypair.generate();

const PROGRAM_ID = new PublicKey(
  "GPgkMzr39YRKXcq8pX2hhvV3gqaGmrxgw9zaSMPBhyQQ"
);

test("Account creation", async () => {
  const lamports = await connection.getMinimumBalanceForRentExemption(
    SWITCHSIZE
  );

  const instructions = SystemProgram.createAccount({
    fromPubkey: ownerAddress.publicKey,
    lamports,
    programId: PROGRAM_ID,
    space: SWITCHSIZE,
    newAccountPubkey: dataAddress.publicKey,
  });

  const createAccTxn = new Transaction();
  createAccTxn.add(instructions);
  const signature = await connection.sendTransaction(createAccTxn, [
    ownerAddress,
    dataAddress,
  ]);

  await connection.confirmTransaction(signature);

  console.log(dataAddress.publicKey.toBase58());
});
