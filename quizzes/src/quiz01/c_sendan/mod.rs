use clap::Parser;
use book::{
   parse_args_add_banner,
   cli_utils::generate_banner,
   err_utils::ErrStr,
   num::floats::comma_floats::CommaFloat,
   string_utils::UppercaseString
};
use libs::types::blockchains::{ Blockchain, Blockchain::AVALANCHE };
use trading::{
   types::{
      modes::execution::{ Execution, Execution::LIVE },
      wallets::Wallet
   },
   wallets::{ factory::connect_wallet, mock::mock_connection }
};

//======================================================
// ----- CLI -------------------------------------------
//======================================================

/// sendan (Old English: "to send") -- a one-shot ERC-20 transfer, e.g.
/// `sendan avalanche 1100 UNDEAD 0x12345...`. No pivots, no replayed
/// state: every invocation is a single, independent send.
#[derive(Debug, Parser)]
#[command(name = "sendan", version = "1.4.0")]
struct Args {
    /// ERC-20 token symbol to send; must have an address entry in 
    ///the <blockchain>.toml's file. e.g. `UNDEAD`
    token: UppercaseString,

    /// Amount of `token` to send. e.g. `1100`
    amount: CommaFloat,

    /// Destination address: `0x` followed by 40 hex characters, 
    /// e.g. `0x1234567890abcdef1234567890abcdef12345678`
    to_address: String,

    /// Blockchain to send on; must match a `data/<blockchain>.toml` file
    #[arg(long, default_value_t=AVALANCHE)]
    blockchain: Blockchain,

    /// Wallet address to send from. e.g. `0xabc...etc'
    #[arg(long, env = "WALLET_ADDRESS")]
    wallet_address: String,

    /// Path to the encrypted keystore file used to sign the transaction
    #[arg(long, env = "KEYSTORE_PATH")]
    keystore_path: String,

    /// Simulate the send without broadcasting a transaction
    #[arg(long, default_value_t = LIVE)]
    dry_run: Execution,

    /// Print verbose debug logging
    #[arg(short = 'd', long, default_value_t = true)]
    debug: bool
}

//=======================================================================
// ----- SEND FN --------------------------------------------------------
//=======================================================================

pub async fn runoff_with_args() -> ErrStr<()> {
    let args = parse_args_add_banner!(Args);
    let amount: f32 = args.amount.into();
    let to = &args.to_address;
    let chain = &args.blockchain;
    let debug = args.debug;
    let wallet = if args.dry_run == LIVE {
       connect_wallet(chain, &args.wallet_address,
                      &args.keystore_path, debug).await?
    } else {
       mock_connection(chain, debug).await?
    };
    runoff_continuation(&wallet, amount, &args.token, to).await
}

async fn runoff_continuation(wallet: &Box<dyn Wallet>, amount: f32, token: &str,
                             to: &str) -> ErrStr<()> {
   wallet.send(token, to, amount).await
}

// =======================================================
// ----- FUNCTIONAL TEST ---------------------------------
//========================================================

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod functional_tests {
   use super::*;
   use paste::paste;
   use book::{
      create_testing,
      async_utils::AsyncTryExt,
      date_utils::{ Dttm, yesterday },
      utils::now
   };
   use libs::types::{
      blockchains::Blockchain::{ AVALANCHE, BINANCE },
      measurable::Measurable
   };

   const AVA: &Blockchain = &AVALANCHE;
   const BIN: &Blockchain = &BINANCE;

   create_testing!("quiz01::c_sendan");

   async fn sender(blockchain: &Blockchain, symbol: &str) -> ErrStr<()> {
      let wallet = mock_connection(blockchain, true).await?;
      let yday = &Dttm::from(yesterday());
      let balances = wallet.balances(yday).await?;
      let token = balances.asset((blockchain.clone(), symbol));
      token.ok_or(format!("No {symbol} in wallet"))
           .async_and_then(async |asset| {
         let balance = asset.sz();
         println!("\ttest wallet {symbol} balance: {balance:.2}");
         let amount = balance / 2.0;
         runoff_continuation(&wallet, amount, symbol, "0x123").await
      }).await
   }
   run!("send_undead", now(sender(AVA, "undead"))?);
   run!("send_avax", now(sender(AVA, "avax"))?);
   run!("send_eth", now(sender(BIN, "eth"))?);
   run!("send_bnb", now(sender(BIN, "bnb"))?);
}
