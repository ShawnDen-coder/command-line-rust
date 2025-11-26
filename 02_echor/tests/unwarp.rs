#[cfg(test)]
mod tests {
    #[test]
    fn test_option_unwrap_some() {
        let value = Some(42);
        // unwrap 会返回内部的值
        assert_eq!(value.unwrap(), 42);
    }

    #[test]
    #[should_panic(expected = "called `Option::unwrap()` on a `None` value")]
    fn test_option_unwrap_none() {
        let value: Option<i32> = None;
        // unwrap 在 None 时会 panic
        value.unwrap();
    }

    #[test]
    fn test_result_unwrap_ok() {
        let value: Result<&str, &str> = Ok("success");
        // unwrap 会返回 Ok 的值
        assert_eq!(value.unwrap(), "success");
    }

    #[test]
    #[should_panic(expected = "called `Result::unwrap()` on an `Err` value")]
    fn test_result_unwrap_err() {
        let value: Result<&str, &str> = Err("error");
        // unwrap 在 Err 时会 panic
        value.unwrap();
    }
}
