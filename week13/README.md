# Week 13 — Позиция ликвидности в Raydium CLMM

**LP Vault** — учебный пул ликвидности на Solana (Anchor 1.1). Пользователи сдают токен в общую казну (`Treasury`) и получают LP-токены — квитанцию на свою долю. Позже казна сама торгует и размещает ликвидность в Raydium CLMM.

## Задание недели
Казна сама становится LP в Raydium: открывает позицию в диапазоне, забирает комиссии, закрывает позицию и переставляет её, когда цена выходит за границы.

## Devnet (`scripts/raydium-devnet.ts`, `WEEK=13`)
| | |
|---|---|
| Программа | [`HKYpREVA…`](https://explorer.solana.com/address/HKYpREVAF7cpu4N2n1bvrkGNu5KEYFp8KwPbCbveNucR?cluster=devnet) |
| Пул CLMM для недели 13 | [`C4MNep1B…`](https://explorer.solana.com/address/C4MNep1BFBWjwiX9xwop49bHhA5apdjJxEtDCDDCebPS?cluster=devnet) (A [`9YQWnoY1…`](https://explorer.solana.com/address/9YQWnoY1NdeXbBGHzdpX6KLXXBy86mLVheuCeK18oqCm?cluster=devnet), B [`Cm8y13Y1…`](https://explorer.solana.com/address/Cm8y13Y1Wwbv1ra55XexL3gKEVSCDQegs6XyyynAd2cr?cluster=devnet)) |
| Treasury | [`F3exJatt…`](https://explorer.solana.com/address/F3exJattyPTozARCXKHisw6jCw6mqNPD9APAjs1pAaKB?cluster=devnet) |
| `set_pair_token` | [tx](https://explorer.solana.com/tx/242nYLU3nw65Tg2maEpP4ERuPYgyUjJ8MEg5aULhB226rt341tb96Qho2k9Z5xRzNk2E8cmguYxat3rumm6xhKSE?cluster=devnet) |
| `deposit` 1 000 A | [tx](https://explorer.solana.com/tx/4HaTRcQQ17ZFKJsdhmyq4SUFnVtDVAU6vvt7iR2HEQyjSwxCK8ayZ3TwLneAnC4tZ1RGmoKEWfMBeDu4YxSTzEpe?cluster=devnet) |
| swap 300 A→B: отклонён / прошёл | [tx](https://explorer.solana.com/tx/2zFTijRTtVWnRkXvK8PduCeowrAoVQ3eE7yuanUKRnYkdNtF7Kwc5vwz363AZE7hmBYDo4QFJJSBCKnoNP2j193x?cluster=devnet) · [tx](https://explorer.solana.com/tx/2uhy6QUV9E22HCFY4gTZM16JPWn9LzujMjxne1pEhQX8ocEzDAGyJwN6gV2PCphypa88cTuwa5qoDoBkUkeCznth?cluster=devnet) |
| **open_position** 0.9496 – 1.0496 (тики −540…540) | [tx](https://explorer.solana.com/tx/2nbzLGoqWLdYwpVFzUMXFtRBRToahccug8GNWefZfRHmjDwSwyDQtrxdG1d18ZnmMo6ADcvndiDHtqFjKrNbe7uV?cluster=devnet) · NFT [`3cYof8Q5…`](https://explorer.solana.com/address/3cYof8Q5J1U7z9KtrxPRnUagPquPeYQXtK8yTusDqMfo?cluster=devnet) |
| 8 встречных обменов по 5 000 с другого кошелька | — |
| **collect_fees** | [tx](https://explorer.solana.com/tx/4SYo6pDuR51S9pRscZKcSDqKY5Tfpfp164gfVMkfgyXabHjbUHAKRmVxZQCe172kJM5zay28VzAsNjaeu1FFCgAg?cluster=devnet) |
| цена ушла до 1.0841 → **close_position** | [tx](https://explorer.solana.com/tx/36atjF4PZ4wuQMsCmxJVchsngYg8VKNe4Qbz7XjWufE61MQz1RBvM8xNZch3MBr5X8mPiwCiVve5nq6DteCfpqNi?cluster=devnet) |
| ребаланс: половина B → A | [tx](https://explorer.solana.com/tx/4sFGvnHMQytaArGDoXmhqyeSuJ6HVfZBZCJsBe8FghYgoeA1uFcMHU3aXHcPuNunfbehnsgeFboJ3c1EfAQKCEb4?cluster=devnet) |
| **open_position** вокруг новой цены 1.0299 – 1.1383 | [tx](https://explorer.solana.com/tx/4LcvmshV7CEjZ8pPTz6zg6toXkmY9fCYZgjowNDfNecAdDfokf1KPpgvhd7R4CQDHzmZWLEy313JkL7v2tpxcEfF?cluster=devnet) |
| **close_position** | [tx](https://explorer.solana.com/tx/2QJxwGcCA1aZT6iG58yF7ru54iA4UzSau3DAgGPJY9KPVMdq12MfHqBMoWtABDuvDnf3DmHZZe2fgb2uymQ9fBHn?cluster=devnet) |
| весь B → A + `resync` | [tx](https://explorer.solana.com/tx/21V8pRiqiME5xxZZFvgjP5Cq3VDuH3K1CgzQn3vFNDqbostnYgRYT6SePVTGLSHxcWG5E1BhonHXUkYHejoXWHtF?cluster=devnet) |
| `withdraw` всех LP | [tx](https://explorer.solana.com/tx/4yoFseUcYSUeqozeZX8ihxn9t22NkVXxHbceezPsm54PZe2fHichxHPDaaA6sGNREPS5tP4adovnFuftf44jv7WG?cluster=devnet) |

Для этой недели создан отдельный пул тем же `scripts/create-pool.ts` (параметры как в неделе 11). Причина: в `Treasury` добавились поля позиции, и казна недели 12 со старой раскладкой данных не читается новой версией программы. Все адреса — в `devnet-pool.json` и `devnet-week13.json`.

## Цифры
| | TOKEN_A | TOKEN_B |
|---|---|---|
| В позицию 1 | 303.89 | 299.19 |
| Комиссии за 8 обменов (`collect_fees`) | +0.3277 | +0.3277 |
| Вернулось из позиции 1 (цена 1.0841, выше диапазона) | 0 | 611.99 |
| Вернулось из позиции 2 | 282.36 | 304.24 |

**Диапазон 1 — ±5 % от цены 0.9996.** Уже, чем позиция кошелька в неделе 11 (±15 %): та же ликвидность даёт больше комиссий, а запаса хватает на обмены сценария до тех пор, пока цену не уводят специально.

Цена вышла **вверх** за диапазон — значит, пул по дороге продал весь наш A, и позиция закрылась одним B. Чтобы открыть новую позицию вокруг цены 1.08, половину B обменяли обратно в A (swap недели 12) и поставили диапазон 1.0299 – 1.1383.

**Итог:** внесено 1 000 A, после всех операций `assets = 959.80`, выведено 959.80 A (−4.0 %). Основная часть потерь — impermanent loss: цену специально двигали на 8 %, и казна продавала B на ребалансе дешевле, чем покупала; плюс комиссии пула 0.25 % на каждом своём обмене. Заработанные комиссии (0.33 + 0.33) это не перекрыли. Количество LP не менялось — убыток распределён между держателями через `assets`, точно так же распределилась бы прибыль.

## Как устроено
- **open_position** → CPI `open_position_with_token22_nft`. NFT позиции принадлежит **PDA казны**. Ренту за NFT и служебные аккаунты Raydium платит админ: с PDA, у которого есть данные, System Program списывать лампорты не даст. Токены Raydium снимает с плательщика, поэтому казна на время вызова делает `approve` админу ровно на `amount_*_max` и сразу `revoke`. Позиция одна (`PositionAlreadyOpen`).
- Ликвидность Raydium считает от `amount_max` базового токена; скрипт сам выбирает, какой токен базовый, чтобы второго хватило.
- **collect_fees** → `decrease_liquidity_v2` с ликвидностью 0: пул отдаёт накопленные комиссии, позиция не трогается.
- **close_position(amount_a_min, amount_b_min)** → `decrease_liquidity_v2` на всю ликвидность (берётся из аккаунта позиции) + `close_position`. Минимумы защищают от проскальзывания. Освободившаяся рента приходит на PDA, и программа возвращает админу всё сверх минимума для `Treasury`.
- Проверки: правильный пул и пара (`WrongPool`), позиция именно этой казны (`NoOpenPosition`), только админ (`Unauthorized`), `resync` нельзя при открытой позиции (`PositionOpen`) или с остатком B (`TokenBNotZero`).

### Swap из недели 12
- `set_pair_token` — админ один раз указывает второй токен пары. Программа заводит `reserve_b` (PDA `["reserve_b", mint]`, владелец — PDA `Treasury`).
- `swap(amount_in, min_amount_out, a_to_b)` — **CPI в Raydium `swap_v2`**. Токены принадлежат PDA, поэтому подписывает тоже PDA (`invoke_signed`); админ только вызывает инструкцию.
- Инструкция Raydium собирается вручную в `src/raydium.rs`: дискриминатор `sha256("global:swap_v2")[..8]`, аргументы в Borsh, аккаунты в порядке Raydium — без внешнего крейта.
- **Slippage.** Скрипт заранее считает ожидаемый выход через Raydium SDK (`PoolUtils.computeAmountOutFormat`) и ставит `min_amount_out` на 1 % ниже. Отдаст пул меньше — Raydium откатит транзакцию целиком.
- **Проверка пула** (`WrongPool`): владелец аккаунта пула — программа Raydium CLMM, mint-ы и хранилища пула совпадают с A/B казны.
- `amount_in = u64::MAX` — обменять весь текущий баланс, без остатков-«пыли».
- После обмена `deployed = true`: `deposit` и `withdraw` отвечают `Deployed`, пока деньги не в TOKEN_A. `resync` пересчитывает `assets` по фактическому балансу и снимает паузу — прибыль или убыток автоматически распределяется по всем LP.
- Всё, что касается пула, — только админ (`Unauthorized`).

## Как повторить
```bash
npm install
anchor build && anchor deploy --provider.cluster devnet
ANCHOR_WALLET=<keypair> npx tsx scripts/create-pool.ts          # свой пул → devnet-pool.json
ANCHOR_PROVIDER_URL=https://api.devnet.solana.com ANCHOR_WALLET=<keypair> WEEK=13 npx tsx scripts/raydium-devnet.ts
npm test
```
Программа больше 400 КБ: если обновление в devnet упирается в размер, сначала `solana program extend <PROGRAM_ID> 200000`.
