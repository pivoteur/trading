use clap::Parser;
use chrono::NaiveDate;

use book::{
   debug,
   not_implemented,
   parse_args_add_banner,
   cli_utils::generate_banner,
   err_utils::ErrStr,
   file_utils::lines_from_file,
   string_utils::UppercaseString,
   utils::get_env
};

use libs::{
   fetchers::pivots::parse_pivots,
   reports::print_tsv_table_d,
   types::{
      blockchains::{ Blockchain, Blockchain::AVALANCHE },
      measurable::Measurable,
      pivots::opens::{ Pivot, pivot_assets },
      quotes::Quotes
   }
};

use trading::{
   consts::COIN_GECKO_API_KEY,
   types::{ modes::execution::Execution, wallets::{ Wallet, quotes } },
   wallets::factory::connect_wallet
};

#[derive(Parser, Debug)]
#[command(name = "dawn")]
#[command(version = "0.0.1")]
struct Cli {
   /// primary token
    primary: UppercaseString,

   /// token pivoted on
    pivot: UppercaseString,

   /// amount of primary to pivot
    amount: f32,

   /// pivot pool wallet address
    #[arg(long)] wallet: String,

   /// blockchain of pivot pool
    #[arg(long, default_value_t = AVALANCHE)] blockchain: Blockchain,

   /// keystore authorizing trades
    #[arg(long)] keystore_path: String,

   /// minimum returned from open-pivot trade
    #[arg(long, default_value_t = 0.0)] floor: f32,

   /// date to run open pivots
   #[arg(long, env = "LE_DATE")]
   date: NaiveDate,

   /// dry-run or live
    #[arg(long, default_value_t = false)] dry_run: bool,

   /// show debugging information
   #[arg(short, long, default_value_t = false)] debug: bool
}

pub async fn runoff_with_args() -> ErrStr<()> {
   let args = parse_args_add_banner!(Cli);
   let mode = Execution::from(args.dry_run);
   let blockchain = &args.blockchain;
   let wallet =
      connect_wallet(blockchain, &args.wallet, &args.keystore_path,
                     args.debug, mode).await?;
   let auth = get_env(COIN_GECKO_API_KEY)?;
   let quotes = quotes(wallet.as_ref(), &auth).await?;
   runoff_continuation(&wallet, &quotes, 
                       &args.primary, args.amount, &args.pivot,
                       &args.date, args.debug).await
}

fn committed(blk: &Blockchain, opens: &[Pivot], tok: &str) -> ErrStr<f32> {
   let assets = pivot_assets(opens)?;
   let mb_asset = assets.asset((blk.clone(), tok));
   mb_asset.and_then(|a| Some(a.sz())).ok_or(format!("No balance for {tok}"))
}

fn open_new_pivots(tok: &str, committed: f32, amount: f32)
      -> ErrStr<Vec<Pivot>> {
   not_implemented!("open_new_pivots", tok, committed, amount)
}

async fn runoff_continuation(wallet: &Box<dyn Wallet>, quotes: &Quotes,
                             primary: &str, amount: f32, pivot: &str,
                             date: &NaiveDate, debug: bool) -> ErrStr<()> {
    debug!("runoff_continuation", debug);
    let balances = wallet.balances(date).await?;
    let blockchain = wallet.blockchain();
    let pool = balances.pool(blockchain, primary, pivot, debug)?;
    let open_path = format!("data/open-pivots-{}.tsv", pool.file_name());
    let file = lines_from_file(&open_path)?;
    let aliases = &quotes.aliases;
    let ((opens, closes), _dt) = parse_pivots(&pool, file, aliases, debug)?;
    

    // 3 scenarii, in order:
    // 1. virtual pivot (let's make the rules for that)
    // 2. actual pivot (we have enough of primary)
    // 3. pass (no resources available)

    let assets_committed = committed(blockchain, &opens, primary)?;
    let new_opens = open_new_pivots(primary, assets_committed, amount)?;
    let mut new_pivots: Vec<Pivot> =
       new_opens.into_iter()
                .chain(opens.into_iter().chain(closes.into_iter()))
                .collect();
    new_pivots.sort_by(|a,b| a.index().cmp(&b.index()));
    print_tsv_table_d(&format!("{pool} pivots"), &new_pivots, debug);
    Ok(())
}
                
/* AI code:

    let locked: f32 =
       open_pivots.iter()
                  .filter(|p| &p.token_out == primary && &p.closed_on == "PENDING")
            .map(|p| p.amount_out).sum();
    let should_execute_on_chain = primary == "UNDEAD"
                               || 
    if should_execute_on_chain {
        let available_funds =
           balances.get(&primary).unwrap_or(&0.0) - locked;
        if available_funds >= amount {
            log!("🎯 Rule match: UNDEAD input. Executing on-chain trade...");
            if let EXECUTED { tx_hash, actual_received, gas_avax } =
               wallet.trade(primary, amount, pivot, None, 0).await? {
               open_pivots.push(OpenPivotRow {
                   id: Uuid::new_v4().to_string(),
                   wallet_address: wallet.wallet_address(),
                   network: blockchain,
                   pair: pool,
                   token_in: primary,
                   token_out: pivot,
                   amount_in: amount,
                   amount_out: actual_received,
                   timestamp: Utc::now().timestamp(),
                   closed_on: s("PENDING"),
                   tx_id_open: tx_hash,
                   tx_id_close: s("PENDING")
               });
            }
        } else {
           log!("⚠️ [DEBUG REMARK] Insufficient physical UNDEAD balance.");
        }
    } else {
        let locked: f32 = open_pivots.iter()
            .filter(|p| &p.token_out == primary && &p.closed_on == "PENDING")
            .map(|p| p.amount_out).sum();
        let available_funds = balances.get(&primary).unwrap_or(&0.0) - locked;
        if available_funds >= amount {
            log!("🔮 Rule fallback: attempting a Virtual Pivot (Locking {})...", primary);
            open_pivots.push(OpenPivotRow {
                id: Uuid::new_v4().to_string(), wallet_address: args.wallet, network: args.network, pair: args.pair,
                token_in: args.token_in, token_out: args.token_out, amount_in: args.amount_in, amount_out: args.amount_out,
                timestamp: Utc::now().timestamp(), closed_on: "PENDING".to_string(),
                tx_id_open: "virtual_pivot".to_string(), tx_id_close: "PENDING".to_string()
            });
        } else { println!("⚠️ [DEBUG REMARK] Insufficient token backing for virtual pivot spacing."); }
    }

    write_csv_table(&open_path, &open_pivots)?;
    Ok(())
}
*/
