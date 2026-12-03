use clap::Parser;

use book::{
   parse_args_add_banner,
   cli_utils::generate_banner,
   csv_utils::list_csv,
   date_utils::Dttm,
   err_utils::ErrStr
};
use libs::types::blockchains::{ Blockchain, Blockchain::AVALANCHE };
use trading::{
   types::{ modes::execution::Execution::LIVE, wallets::Wallet },
   wallets::factory::connect_wallet
};

//----- CLI -------------------------------------------------------

#[derive(Debug, Parser)]
#[command(name = "gelic")]
#[command(version = "1.4.1")]
struct Args {
    /// The wallet to read. Required -- no env fallback.
    wallet_address: String,

    /// date for which we get the wallet balances
    #[arg(long, env = "LE_DATE")]
    date: Dttm,

    /// Which chain's data/{blockchain}.toml to load.
    #[arg(long, default_value_t = AVALANCHE)]
    blockchain: Blockchain,

    /// Print debugging information
    #[arg(short, long)]
    debug: bool
}

//----- Wallet Read ---------------------------------------------

pub async fn runoff_with_args() -> ErrStr<()> {
    let args = parse_args_add_banner!(Args);
    let faux_keystore = "xyz";
    let wallet = connect_wallet(&args.blockchain, &args.wallet_address,
                                faux_keystore,  args.debug, LIVE).await?;
    runoff_continuation(&wallet, &args.date).await
}

async fn runoff_continuation(wallet: &Box<dyn Wallet>, date: &Dttm)
      -> ErrStr<()> {
   let balances = wallet.balances(date).await?;
   println!("{}", list_csv(&[balances], true));
   Ok(())
}

//----- FUNCTIONAL TESTS -------------------------------------------------------

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
pub mod functional_tests {
    use super::*;
    use paste::paste;
    use book::{ create_testing, date_utils::yesterday, utils::now };
    use libs::types::blockchains::Blockchain::BINANCE;
    use trading::wallets::mock::mock_connection;

    create_testing!("quiz01::b_gelic");

    async fn run_gelic(blk: &Blockchain) -> ErrStr<()> {
        let wallet = mock_connection(blk, true).await?;
        let yday = &Dttm::from(yesterday());
        runoff_continuation(&wallet, yday).await
    }
    run!("gelic_avalanche", now(run_gelic(&AVALANCHE)));
    run!("gelic_binance", now(run_gelic(&BINANCE)));
}
