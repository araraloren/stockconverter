use reqwest::Client;

use crate::{Exchange, Stock};

#[derive(Debug)]
pub struct Local {
    pub reqwest: Client,
}

impl Local {
    pub async fn init(builder: reqwest::ClientBuilder) -> color_eyre::Result<Self> {
        let reqwest = builder.build()?;

        Ok(Self { reqwest })
    }
}

#[derive(Debug, Clone, Default)]
pub struct Input {
    pub key: String,
}

impl crate::QueryInput for Input {
    fn set_keyword(&mut self, keyword: String) {
        self.key = keyword;
    }
}

#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct Output {
    code: String,
    name: String,
}

impl TryFrom<Output> for Stock {
    type Error = color_eyre::Report;

    fn try_from(value: Output) -> Result<Self, Self::Error> {
        let exchange = Exchange::guess_from_stock(&value.code);

        Ok(Stock {
            name: value.name,
            code: value.code,
            exchange: exchange?,
        })
    }
}

impl crate::Search for Local {
    type Input = Input;
    type Output = Output;

    async fn search_all(&self, info: &Self::Input) -> color_eyre::Result<Vec<Self::Output>> {
        use neure::prelude::*;

        let code = neu::digit(10).many1();
        let name = neu::whitespace().not().many1();
        let parser = code.sep_once(neu::whitespace().many1(), name);

        if let Ok((digit, name)) = CharsCtx::new(&info.key).ctor(&parser) {
            Ok(vec![Self::Output {
                code: digit.to_string(),
                name: name.to_string(),
            }])
        } else {
            Err(color_eyre::eyre::eyre!("parsing input failed"))
        }
    }
}
