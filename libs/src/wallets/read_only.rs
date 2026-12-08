use std::fmt;

use async_trait::async_trait;

use crate::{
   implementation::fetchers::tokens::fetch_token_registry,
   types::{
      tokens::TokenRegistry,
      trades::{ Trade, Trade::SIMULATED },
      wallets::Wallet
   }
};

use book::{ debug, not_implemented, err_utils::ErrStr, string_utils::s };

use libs::types::blockchains::Blockchain;

// ----- READ ONLY -------------------------------------------------------

#[derive(Debug)]
pub struct ReadOnlyWallet {
   blockchain: Blockchain,
   addy: String,
   tokens: TokenRegistry,
   debug: bool
}

#[async_trait(?Send)]
impl Wallet for ReadOnlyWallet {
   async fn do_send(&self, _token: &str, _to: &str, _amt: f32) -> ErrStr<()> {
      debug!("do_send", self.debug());
      log!("simulated-send (mock)");
      // a do-nothing method
      Ok(())
   }
   async fn do_trade(&self, _from: &str, _amount: f32, _to: &str,
                     _min_floor: f32, _slippage: u16, _swap: f32)
         -> ErrStr<Trade> {
      debug!("do_trade", self.debug());
      // do-nothing method
      log!("simulated-trade (mock)");
      Ok(SIMULATED)
   }
   fn blockchain(&self) -> &Blockchain { &self.blockchain }
   fn keystore_path(&self) -> &str { not_implemented!("keystore_path") }
   fn wallet_address(&self) -> &str { &self.addy }
   fn debug(&self) -> bool { self.debug }
   fn token_registry(&self) -> &TokenRegistry { &self.tokens }
   fn mode(&self) -> String { s("READ_ONLY") }
   fn fmt_wallet(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
      // You can use the concrete type's format logic here
      write!(f, "{:?}", self)
   }
}

pub async fn read_only_wallet(blockchain: &Blockchain, addy: &str, debug: bool)
      -> ErrStr<Box<dyn Wallet>> {
   let tokens = fetch_token_registry(blockchain).await?;
   let wallet = ReadOnlyWallet {
      blockchain: blockchain.clone(),
      addy: addy.to_string(),
      tokens,
      debug
   };
   Ok(Box::new(wallet))
}

// ----- TESTS -------------------------------------------------------

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod test_data {
   pub const TEST_ADDY: &'static str = "0xmock_address";
}

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod functional_tests {
   use super::*;
   use super::test_data::TEST_ADDY;
   use paste::paste;
   use book::{ create_testing, utils::now };
   use libs::types::blockchains::Blockchain::{ AVALANCHE, BINANCE };


   create_testing!("wallets::read_only");

   run!("connection_avalanche", " (read_only)", {
      let wallet = now(read_only_wallet(&AVALANCHE, TEST_ADDY, true))?;
      println!("My Avalanche wallet is:\n{wallet}");
   });
   run!("connection_binance", " (read_only)", {
      let wallet = now(read_only_wallet(&BINANCE, TEST_ADDY, true))?;
      println!("My Binance wallet is:\n{wallet}");
   });
   run!("quotes_avalanche", " (read_only)", {
      let wallet = now(read_only_wallet(&AVALANCHE, TEST_ADDY, true))?;
      let quote = now(wallet.quote("AVAX"))?;
      println!("AVAX quote: {quote}");
   });
   run!("quotes_binance", " (read_only)", {
      let wallet = now(read_only_wallet(&BINANCE, TEST_ADDY, true))?;
      let quote = now(wallet.quote("BNB"))?;
      println!("BNB quote: {quote}");
   });
   run!("send_avalanche", " (read_only)", {
      let wallet = now(read_only_wallet(&AVALANCHE, TEST_ADDY, true))?;
      now(wallet.send("undead", "0x123", 500_000.0))?;
   });
   run!("send_binance", " (read_only)", {
      let wallet = now(read_only_wallet(&BINANCE, TEST_ADDY, true))?;
      now(wallet.send("link", "0xabc", 50.0))?;
   });
   run!("trade_avalanche", " (read_only)", {
      let wallet = now(read_only_wallet(&AVALANCHE, TEST_ADDY, true))?;
      now(wallet.trade("BTC", 0.1, "eth", None, 0))?;
   });
   run!("trade_binance", " (read_only)", {
      let wallet = now(read_only_wallet(&BINANCE, TEST_ADDY, true))?;
      now(wallet.trade("BNB", 0.2, "doge", Some(1000.0), 0))?;
   });
}

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod tests {
   use super::*;
   use super::test_data::TEST_ADDY;
   use book::date_utils::{ Dttm, yesterday };
   use libs::types::blockchains::Blockchain::{ AVALANCHE, BINANCE };

   #[tokio::test] async fn fail_balances_avalanche_bad_addy() -> ErrStr<()> {
      let wallet = read_only_wallet(&AVALANCHE, TEST_ADDY, true).await?;
      let yday = &Dttm::from(yesterday());
      let balances = wallet.balances(yday).await;
      assert!(balances.is_err());
      if let Err(err) = balances  {
         assert!(err.contains("RPC error"));
         Ok(())
      } else {
         Err(format!("Result not err for balances on {TEST_ADDY}"))
      }
   }
   #[tokio::test] async fn fail_balances_binance_bad_addy() -> ErrStr<()> {
      let wallet = read_only_wallet(&BINANCE, TEST_ADDY, true).await?;
      let yday = &Dttm::from(yesterday());
      let balances = wallet.balances(yday).await;
      assert!(balances.is_err());
      if let Err(err) = balances {
         assert!(err.contains("RPC error"));
         Ok(())
      } else {
         Err(format!("Result not err for balances on {TEST_ADDY}"))
      }
   }
}
