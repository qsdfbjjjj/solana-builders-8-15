import * as anchor from "@anchor-lang/core";
import { Program } from "@anchor-lang/core";
import { Keypair, LAMPORTS_PER_SOL, PublicKey } from "@solana/web3.js";
import { TOKEN_PROGRAM_ID, createMint, getAccount, getMint } from "@solana/spl-token";
import { assert, expect } from "chai";
import type { LpVault } from "../target/types/lp_vault";

describe("lp_vault — неделя 8: каркас", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.lpVault as Program<LpVault>;
  const conn = provider.connection;
  const admin = provider.wallet as anchor.Wallet;
  const alice = Keypair.generate();
  const bob = Keypair.generate();

  let tokenMint: PublicKey;
  let treasury: PublicKey, vaultTokens: PublicKey, lpMint: PublicKey;
  const pda = (seeds: (Buffer | Uint8Array)[]) => PublicKey.findProgramAddressSync(seeds, program.programId)[0];
  const card = (user: PublicKey) => pda([Buffer.from("member"), treasury.toBuffer(), user.toBuffer()]);

  before(async () => {
    for (const k of [alice, bob]) {
      const sig = await conn.requestAirdrop(k.publicKey, 2 * LAMPORTS_PER_SOL);
      await conn.confirmTransaction({ signature: sig, ...(await conn.getLatestBlockhash()) }, "confirmed");
    }
    tokenMint = await createMint(conn, admin.payer, admin.publicKey, null, 6);
    treasury = pda([Buffer.from("treasury"), tokenMint.toBuffer()]);
    vaultTokens = pda([Buffer.from("reserve_a"), tokenMint.toBuffer()]);
    lpMint = pda([Buffer.from("lp_mint"), tokenMint.toBuffer()]);
  });

  it("open_treasury: создаёт настройки, хранилище и LP-токен", async () => {
    await program.methods.openTreasury()
      .accounts({ admin: admin.publicKey, tokenMint, tokenProgram: TOKEN_PROGRAM_ID })
      .rpc();

    const v = await program.account.treasury.fetch(treasury);
    assert.ok(v.admin.equals(admin.publicKey));
    assert.ok(v.tokenMint.equals(tokenMint));
    assert.ok(v.reserveA.equals(vaultTokens));
    assert.ok(v.lpMint.equals(lpMint));
    assert.equal(v.assets.toNumber(), 0);
    assert.equal(v.lpSupply.toNumber(), 0);

    // хранилищем и LP-токеном распоряжается PDA treasury, а не админ
    const vt = await getAccount(conn, vaultTokens);
    assert.ok(vt.owner.equals(treasury));
    const sm = await getMint(conn, lpMint);
    assert.ok(sm.mintAuthority!.equals(treasury));
    assert.equal(sm.decimals, 6);
  });

  it("open_treasury: второй treasury для того же токена — ошибка", async () => {
    try {
      await program.methods.openTreasury()
        .accounts({ admin: admin.publicKey, tokenMint, tokenProgram: TOKEN_PROGRAM_ID }).rpc();
      assert.fail("должно было упасть");
    } catch (e: any) {
      expect(String(e)).to.not.include("должно было упасть"); // аккаунт уже существует → транзакция отклонена
    }
  });

  it("register_member: у каждого пользователя своя карточка", async () => {
    for (const u of [alice, bob]) {
      await program.methods.registerMember()
        .accounts({ user: u.publicKey, treasury }).signers([u]).rpc();
      const c = await program.account.member.fetch(card(u.publicKey));
      assert.ok(c.owner.equals(u.publicKey));
      assert.ok(c.treasury.equals(treasury));
      assert.equal(c.contributed.toNumber(), 0);
      assert.equal(c.lp.toNumber(), 0);
    }
    assert.notEqual(card(alice.publicKey).toBase58(), card(bob.publicKey).toBase58());
  });

  it("register_member: вторая карточка того же пользователя — ошибка", async () => {
    try {
      await program.methods.registerMember()
        .accounts({ user: alice.publicKey, treasury }).signers([alice]).rpc();
      assert.fail("должно было упасть");
    } catch (e: any) {
      expect(String(e)).to.not.include("должно было упасть"); // аккаунт уже существует → транзакция отклонена
    }
  });
});
