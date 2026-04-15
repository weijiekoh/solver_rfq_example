use renegade_sdk::{ExternalMatchClient, ExternalOrderBuilderV2};

const USDC: &str = "0xaf88d065e77c8cc2239327c5edb3a432268e5831";
const PRICE_REPORTER_URL: &str = "https://mainnet.price-reporter.renegade.fi:3000";
const USDC_NOTIONAL_ATOMS: u128 = 10_000_000; // 10 USDC (6 decimals)

// (base_mint, quote_mint, base_ticker, base_decimals)
const PAIRS: &[(&str, &str, &str, u32)] = &[
    ("0x2f2a2543b76a4166549f7aab2e75bef0aefc5b0f", USDC, "WBTC", 8),
    ("0x82af49447d8a07e3bd95bd0d56f35241523fbab1", USDC, "WETH", 18),
    ("0x912ce59144191c1204e64559fe8253a0e49e6548", USDC, "ARB", 18),
    ("0xfc5a1a6eb076a2c7ad06ed22c90d7e710e35ad0a", USDC, "GMX", 18),
    ("0x0c880f6761f1af8d9aa9c466984b80dab9a8c9e8", USDC, "PENDLE", 18),
    ("0x13ad51ed4f1b7e9dc168d8a00cb3f4ddd85efa60", USDC, "LDO", 18),
    ("0xf97f4df75117a78c1a5a0dbb814af92458539fb4", USDC, "LINK", 18),
    ("0x11cdb42b0eb46d95f990bedd4695a6e3fa034978", USDC, "CRV", 18),
    ("0xfa7f8980b0f1e64a2062791cc3b0871572f1f7f0", USDC, "UNI", 18),
    ("0x6985884c4392d348587b19cb9eaaf157f13271cd", USDC, "ZRO", 18),
    ("0x289ba1701c2f088cf0faf8b3705246331cb8a839", USDC, "LPT", 18),
    ("0x9623063377ad1b27544c965ccd7342f7ea7e88c7", USDC, "GRT", 18),
    ("0x354a6da3fcde098f8389cad84b0182725c6c91de", USDC, "COMP", 18),
    ("0x4cb9a7ae498cedcbb5eae9f25736ae7d428c9d66", USDC, "XAI", 18),
    ("0x7189fb5b6504bbff6a852b13b7b82a3c118fdc27", USDC, "ETHFI", 18),
];

async fn fetch_price(http: &reqwest::Client, base_mint: &str) -> eyre::Result<f64> {
    let url = format!("{PRICE_REPORTER_URL}/price/renegade-{}", base_mint.to_lowercase());
    let body = http.get(&url).send().await?.error_for_status()?.text().await?;
    Ok(body.trim().parse()?)
}

pub async fn request_and_print_quote(
    client: &ExternalMatchClient,
    label: &str,
    input_mint: &str,
    output_mint: &str,
    input_amount: u128,
) -> eyre::Result<()> {
    let order = ExternalOrderBuilderV2::new()
        .input_mint(input_mint)
        .output_mint(output_mint)
        .input_amount(input_amount)
        .build()?;

    match client.request_quote_v2(order).await? {
        Some(q) => println!(
            "received quote: [{label}] send {} {} -> receive {} {} (price {})",
            q.quote.send.amount,
            q.quote.send.mint,
            q.quote.receive.amount,
            q.quote.receive.mint,
            q.quote.price.price,
        ),
        None => println!("[{label}] no quote available"),
    }
    Ok(())
}

#[tokio::test]
async fn rfq_quotes_arbitrum_one() -> eyre::Result<()> {
    let api_key = std::env::var("EXTERNAL_MATCH_KEY")?;
    let api_secret = std::env::var("EXTERNAL_MATCH_SECRET")?;
    let client = ExternalMatchClient::new_arbitrum_one_client(&api_key, &api_secret)?;
    let http = reqwest::Client::new();

    for (base, quote, ticker, decimals) in PAIRS {
        let price = fetch_price(&http, base).await?;
        println!("\n{ticker} base={base}; quote={quote}; price={price} USD");

        // BUY base: spend 10 USDC, receive base
        let buy_label = format!("BUY {ticker}");
        request_and_print_quote(&client, &buy_label, quote, base, USDC_NOTIONAL_ATOMS).await?;

        // SELL base: send ~10 USDC worth of base, receive USDC
        let base_atoms = ((10.0 / price) * 10f64.powi(*decimals as i32)) as u128;
        let sell_label = format!("SELL {ticker}");
        request_and_print_quote(&client, &sell_label, base, quote, base_atoms).await?;
    }
    Ok(())
}
