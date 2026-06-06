export type Escrow = {
  escrow_id: string;
  offer_pda: string;
  maker_wallet: string;
  taker_wallet?: string | null;
  mint: string;
  amount: string;
  expiry_ts: number;
  status: string;
  onchain_signature?: string | null;
};

const API_BASE_URL = process.env.NEXT_PUBLIC_API_BASE_URL ?? "http://localhost:8081";

export async function listEscrows(): Promise<Escrow[]> {
  const response = await fetch(`${API_BASE_URL}/api/escrows`);
  if (!response.ok) {
    throw new Error("failed to load escrows");
  }
  return response.json();
}
