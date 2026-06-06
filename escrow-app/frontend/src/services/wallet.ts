import { Connection, PublicKey } from "@solana/web3.js";

export const connection = new Connection(
  process.env.NEXT_PUBLIC_SOLANA_RPC_URL ?? "http://localhost:8899",
  "confirmed"
);

export function parseWallet(address: string): PublicKey {
  return new PublicKey(address);
}
