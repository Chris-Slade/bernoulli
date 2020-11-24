use anyhow::{ensure, Result};

fn main() -> Result<()> {
    println!("Hello, world!");
    Ok(())
}

fn choose(n: f64, k: f64) -> Result<f64> {
    Ok(fact(n)? / (fact(k)? * fact(n - k)?))
}

fn fact(n: f64) -> Result<f64> {
    ensure!(n >= 0., "factorial <0 is not defined");
    let mut total = 1;
    for n in 2..=(n as i32) {
        total *= n;
    }
    Ok(total as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fact() {
        assert!(fact(-1.).is_err());
        assert_eq!(fact(0.).unwrap(), 1.0);
        assert_eq!(fact(1.).unwrap(), 1.0);
        assert_eq!(fact(5.).unwrap(), 120.);
    }

    #[test]
    fn test_choose() {
        assert!(choose(1., -1.).is_err());
        assert!(choose(-1., 1.).is_err());
        assert!(choose(3., 7.).is_err());
        assert_eq!(choose(1., 1.).unwrap(), 1.);
        assert_eq!(choose(7., 3.).unwrap(), 35.);
    }
}
