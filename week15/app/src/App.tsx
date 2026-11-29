import { useCallback, useEffect, useMemo, useState } from "react";
import { useAnchorWallet, useConnection } from "@solana/wallet-adapter-react";
import { WalletMultiButton } from "@solana/wallet-adapter-react-ui";
import { BN } from "@anchor-lang/core";
import { PublicKey } from "@solana/web3.js";
import {
  TOKEN_PROGRAM_ID, createAssociatedTokenAccountIdempotentInstruction, getAssociatedTokenAddressSync,
} from "@solana/spl-token";
import {
  DEFAULT_MINT, DEFAULT_POOL, balanceOf, cardAddr, explorer, fmt, makeProgram, poolPrice, short, supplyOf, toUi, vaultAddrs,
} from "./treasury";

type VaultView = {
  admin: PublicKey; deployed: boolean; assets: number; lpSupply: number;
  a: number; b: number; shareSupply: number; price: number | null; positionNft: string | null; pairSet: boolean;
};
type Me = { card: boolean; contributed: number; cardShares: number; tokenA: number; lp: number };

const mintFromUrl = () => new URLSearchParams(location.search).get("mint") ?? DEFAULT_MINT;

export default function App() {
  const { connection } = useConnection();
  const wallet = useAnchorWallet();
  const mint = useMemo(() => new PublicKey(mintFromUrl()), []);
  const addrs = useMemo(() => vaultAddrs(mint), [mint]);
  const program = useMemo(() => makeProgram(connection, wallet), [connection, wallet]);

  const [treasury, setVault] = useState<VaultView | null | "missing">(null);
  const [me, setMe] = useState<Me | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [note, setNote] = useState<{ ok: boolean; text: string; sig?: string } | null>(null);
  const [depAmt, setDepAmt] = useState("100");
  const [wdAmt, setWdAmt] = useState("");

  const load = useCallback(async () => {
    const v = await program.account.treasury.fetchNullable(addrs.treasury);
    if (!v) { setVault("missing"); return; }
    const none = PublicKey.default.toBase58();
    const pool = v.positionPool.toBase58() !== none ? v.positionPool : new PublicKey(DEFAULT_POOL);
    const [a, b, shareSupply, price] = await Promise.all([
      balanceOf(connection, addrs.vaultA), balanceOf(connection, addrs.vaultB),
      supplyOf(connection, addrs.lpMint), poolPrice(connection, pool, mint).catch(() => null),
    ]);
    setVault({
      admin: v.admin, deployed: v.deployed, assets: toUi(v.assets), lpSupply: toUi(v.lpSupply),
      a, b, shareSupply, price, pairSet: v.tokenMintB.toBase58() !== none,
      positionNft: v.positionNft.toBase58() !== none ? v.positionNft.toBase58() : null,
    });
    if (wallet) {
      const card = await program.account.member.fetchNullable(cardAddr(addrs.treasury, wallet.publicKey));
      const [tokenA, lp] = await Promise.all([
        balanceOf(connection, getAssociatedTokenAddressSync(mint, wallet.publicKey)),
        balanceOf(connection, getAssociatedTokenAddressSync(addrs.lpMint, wallet.publicKey)),
      ]);
      setMe({ card: !!card, contributed: card ? toUi(card.contributed) : 0, cardShares: card ? toUi(card.lp) : 0, tokenA, lp });
    } else setMe(null);
  }, [program, connection, addrs, mint, wallet]);

  useEffect(() => { load().catch((e) => setNote({ ok: false, text: String(e?.message ?? e) })); }, [load]);

  const run = async (label: string, fn: () => Promise<string>) => {
    setBusy(label); setNote(null);
    try {
      const sig = await fn();
      setNote({ ok: true, text: `${label}: готово`, sig });
      await load();
    } catch (e: any) {
      const code = e?.error?.errorCode?.code;
      const msg = e?.error?.errorMessage ?? e?.message ?? String(e);
      setNote({ ok: false, text: code ? `${code}: ${msg}` : msg });
    } finally { setBusy(null); }
  };

  const u = (s: string) => new BN(Math.round(Number(s.replace(",", ".")) * 1e6));
  const userAccounts = () => {
    const user = wallet!.publicKey;
    return {
      user, tokenMint: mint, tokenProgram: TOKEN_PROGRAM_ID,
      userTokenAccount: getAssociatedTokenAddressSync(mint, user),
      userLpAccount: getAssociatedTokenAddressSync(addrs.lpMint, user),
    };
  };
  const createCard = () => run("Карточка", () =>
    program.methods.registerMember().accounts({ user: wallet!.publicKey, treasury: addrs.treasury }).rpc());
  const deposit = () => run("Депозит", () => {
    const acc = userAccounts();
    return program.methods.deposit(u(depAmt)).accounts(acc).preInstructions([
      createAssociatedTokenAccountIdempotentInstruction(acc.user, acc.userLpAccount, acc.user, addrs.lpMint),
    ]).rpc();
  });
  const withdraw = (all = false) => run("Вывод", () =>
    program.methods.withdraw(all ? new BN(Math.round((me?.lp ?? 0) * 1e6)) : u(wdAmt)).accounts(userAccounts()).rpc());
  const sync = () => run("resync", () =>
    program.methods.resync().accounts({ admin: wallet!.publicKey, treasury: addrs.treasury, reserveA: addrs.vaultA, reserveB: addrs.vaultB } as any).rpc());

  const v = treasury && treasury !== "missing" ? treasury : null;
  const sharePrice = v && v.lpSupply > 0 ? v.assets / v.lpSupply : 1;
  const isAdmin = !!(wallet && v && v.admin.equals(wallet.publicKey));
  const inPosition = v ? Math.max(0, v.assets - v.a - v.b * (v.price ?? 1)) : 0;
  const parts = v ? [
    { k: "A", label: "TOKEN_A в treasury", val: v.a },
    { k: "B", label: "TOKEN_B в treasury (в A)", val: v.b * (v.price ?? 1) },
    { k: "P", label: "в позиции Raydium (оценка)", val: v.positionNft ? inPosition : 0 },
  ] : [];
  const total = parts.reduce((s, p) => s + p.val, 0) || 1;
  const myValue = me ? me.lp * sharePrice : 0;

  return (
    <div className="page">
      <header className="top">
        <div className="brand"><span className="mark" aria-hidden /> LP Vault <span className="net">devnet</span></div>
        <WalletMultiButton />
      </header>

      {treasury === null && <p className="muted pad">Читаю treasury из блокчейна…</p>}
      {treasury === "missing" && (
        <p className="pad">Vault для токена <code>{short(mint)}</code> не найден. Создайте его скриптом <code>npm run devnet</code> или откройте сайт с <code>?mint=&lt;TOKEN_A&gt;</code>.</p>
      )}

      {v && (
        <>
          <section className="hero">
            <div>
              <p className="eyebrowless">Цена одной доли</p>
              <h1><span className="num">{fmt(sharePrice, 4)}</span> TOKEN_A</h1>
              <p className="lede">
                В treasury {fmt(v.assets)} TOKEN_A на {fmt(v.lpSupply)} LP-токенов.
                Доход или убыток позиции меняет цену доли, а количество долей у каждого остаётся прежним.
              </p>
            </div>
            <div className={`status ${v.deployed ? "market" : "idle"}`}>
              <strong>{v.deployed ? "Средства в рынке" : "Обычный режим"}</strong>
              <span>{v.deployed ? "Депозит и вывод на паузе, пока админ не вернёт всё в TOKEN_A" : "Депозит и вывод открыты"}</span>
            </div>
          </section>

          <section className="pot" aria-label="Где лежат деньги treasury">
            <div className="bar">
              {parts.map((p) => p.val > 0 && <span key={p.k} className={`seg s${p.k}`} style={{ flexGrow: p.val / total }} title={`${p.label}: ${fmt(p.val)}`} />)}
            </div>
            <ul className="legend">
              {parts.map((p) => <li key={p.k}><i className={`dot s${p.k}`} />{p.label} <b className="num">{fmt(p.val)}</b></li>)}
            </ul>
          </section>

          <div className="cols">
            <section className="panel">
              <h2>Мой счёт</h2>
              {!wallet && <p className="muted">Подключите кошелёк (Phantom, сеть Devnet), чтобы вносить и выводить токены.</p>}
              {wallet && me && (
                <>
                  <dl className="facts">
                    <div><dt>TOKEN_A на кошельке</dt><dd className="num">{fmt(me.tokenA)}</dd></div>
                    <div><dt>Мои LP-токены</dt><dd className="num">{fmt(me.lp)}</dd></div>
                    <div><dt>Они стоят сейчас</dt><dd className="num">{fmt(myValue)} A</dd></div>
                  </dl>
                  {!me.card ? (
                    <div className="act">
                      <p>Сначала создайте карточку: личный аккаунт в этом treasury, без неё депозит невозможен.</p>
                      <button onClick={createCard} disabled={!!busy}>{busy === "Карточка" ? "Создаю…" : "Создать карточку"}</button>
                    </div>
                  ) : (
                    <>
                      <form className="act" onSubmit={(e) => { e.preventDefault(); deposit(); }}>
                        <label htmlFor="dep">Внести TOKEN_A</label>
                        <div className="row">
                          <input id="dep" inputMode="decimal" value={depAmt} onChange={(e) => setDepAmt(e.target.value)} />
                          <button disabled={!!busy || v.deployed}>{busy === "Депозит" ? "Вношу…" : "Внести"}</button>
                        </div>
                        <small className="muted">Получите ≈ {fmt(Number(depAmt.replace(",", ".")) / sharePrice || 0)} lp</small>
                      </form>
                      <form className="act" onSubmit={(e) => { e.preventDefault(); withdraw(); }}>
                        <label htmlFor="wd">Вернуть lp и забрать TOKEN_A</label>
                        <div className="row">
                          <input id="wd" inputMode="decimal" placeholder="0" value={wdAmt} onChange={(e) => setWdAmt(e.target.value)} />
                          <button disabled={!!busy || v.deployed || !wdAmt}>{busy === "Вывод" ? "Вывожу…" : "Вывести"}</button>
                          <button type="button" className="ghost" disabled={!!busy || v.deployed || !me.lp} onClick={() => withdraw(true)}>Всё</button>
                        </div>
                        <small className="muted">Получите ≈ {fmt(Number(wdAmt.replace(",", ".")) * sharePrice || 0)} TOKEN_A</small>
                      </form>
                    </>
                  )}
                </>
              )}
            </section>

            <section className="panel">
              <h2>Пул Raydium CLMM</h2>
              <dl className="facts">
                <div><dt>Цена пула</dt><dd className="num">{v.price ? `1 A = ${fmt(v.price, 4)} B` : "—"}</dd></div>
                <div><dt>Позиция treasury</dt><dd>{v.positionNft ? <a href={explorer("address", v.positionNft)} target="_blank" rel="noreferrer">NFT {short(v.positionNft)}</a> : "нет"}</dd></div>
                <div><dt>Пара токенов</dt><dd>{v.pairSet ? "задана" : "не задана"}</dd></div>
              </dl>
              <p className="muted">
                Swap, открытие и закрытие позиции делает только администратор (скрипт <code>scripts/raydium-devnet.ts</code>).
                Программа сама подписывает все операции с пулом от имени treasury.
              </p>
              {isAdmin && (
                <div className="act admin">
                  <p><b>Вы администратор этого treasury.</b> Когда позиция закрыта и весь TOKEN_B обменян обратно, верните treasury в обычный режим.</p>
                  <button onClick={sync} disabled={!!busy || !v.deployed}>resync</button>
                </div>
              )}
              <ul className="links">
                <li><a href={explorer("address", addrs.treasury.toBase58())} target="_blank" rel="noreferrer">Treasury в Explorer</a></li>
                <li><a href={explorer("address", mint.toBase58())} target="_blank" rel="noreferrer">TOKEN_A</a></li>
              </ul>
            </section>
          </div>
        </>
      )}

      {note && (
        <div className={`toast ${note.ok ? "ok" : "err"}`} role="status">
          {note.text} {note.sig && <a href={explorer("tx", note.sig)} target="_blank" rel="noreferrer">транзакция</a>}
          <button className="x" aria-label="Закрыть" onClick={() => setNote(null)}>×</button>
        </div>
      )}
    </div>
  );
}
