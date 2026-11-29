import { AnchorProvider, Program, type Wallet } from "@anchor-lang/core";
import { Connection, PublicKey } from "@solana/web3.js";
import { getAccount, getMint } from "@solana/spl-token";
import idl from "./idl/lp_vault.json";
import type { LpVault } from "./idl/lp_vault";

export const RPC = import.meta.env.VITE_RPC ?? "https://api.devnet.solana.com";
export const PROGRAM_ID = new PublicKey(idl.address);
/** Демо-treasury из недели 13 (можно сменить через ?mint=<TOKEN_A>). */
export const DEFAULT_MINT = "9YQWnoY1NdeXbBGHzdpX6KLXXBy86mLVheuCeK18oqCm";
export const DEFAULT_POOL = "C4MNep1BFBWjwiX9xwop49bHhA5apdjJxEtDCDDCebPS";
export const CLMM = new PublicKey("DRayAUgENGQBKVaX8owNhgzkEDyoHTGVEGHVJT1E9pfH");
export const DECIMALS = 6;

export const pda = (seeds: (Buffer | Uint8Array)[]) => PublicKey.findProgramAddressSync(seeds, PROGRAM_ID)[0];
export const vaultAddrs = (mint: PublicKey) => ({
  treasury: pda([Buffer.from("treasury"), mint.toBuffer()]),
  vaultA: pda([Buffer.from("reserve_a"), mint.toBuffer()]),
  vaultB: pda([Buffer.from("reserve_b"), mint.toBuffer()]),
  lpMint: pda([Buffer.from("lp_mint"), mint.toBuffer()]),
});
export const cardAddr = (treasury: PublicKey, user: PublicKey) =>
  pda([Buffer.from("member"), treasury.toBuffer(), user.toBuffer()]);

const readonlyWallet: Wallet = {
  publicKey: PublicKey.default,
  signTransaction: async () => { throw new Error("Подключите кошелёк"); },
  signAllTransactions: async () => { throw new Error("Подключите кошелёк"); },
} as unknown as Wallet;

export function makeProgram(conn: Connection, wallet?: unknown) {
  const provider = new AnchorProvider(conn, (wallet as Wallet | undefined) ?? readonlyWallet, { commitment: "confirmed" });
  return new Program<LpVault>(idl as LpVault, provider);
}

export const toUi = (raw: bigint | number | { toString(): string }) => Number(raw.toString()) / 10 ** DECIMALS;
export const fmt = (n: number, d = 2) => n.toLocaleString("ru-RU", { minimumFractionDigits: d, maximumFractionDigits: d });
export const short = (k: PublicKey | string) => { const s = k.toString(); return `${s.slice(0, 4)}…${s.slice(-4)}`; };
export const explorer = (kind: "address" | "tx", v: string) => `https://explorer.solana.com/${kind}/${v}?cluster=devnet`;

/** Цена пула Raydium CLMM прямо из аккаунта: sqrt_price_x64 (смещение 253), без SDK. */
export async function poolPrice(conn: Connection, pool: PublicKey, mintA: PublicKey) {
  const info = await conn.getAccountInfo(pool);
  if (!info || !info.owner.equals(CLMM)) return null;
  const d = info.data;
  const mint0 = new PublicKey(d.subarray(73, 105));
  const dec0 = d[233], dec1 = d[234];
  let sqrt = 0n;
  for (let i = 15; i >= 0; i--) sqrt = (sqrt << 8n) | BigInt(d[253 + i]);
  const p = (Number(sqrt) / 2 ** 64) ** 2 * 10 ** (dec0 - dec1); // цена token_0 в token_1
  return mint0.equals(mintA) ? p : 1 / p;
}

export async function balanceOf(conn: Connection, acc: PublicKey) {
  try { return toUi((await getAccount(conn, acc, "confirmed")).amount); } catch { return 0; }
}
export async function supplyOf(conn: Connection, mint: PublicKey) {
  try { return toUi((await getMint(conn, mint, "confirmed")).supply); } catch { return 0; }
}
