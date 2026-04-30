// Constitution test suite — Step 7 validation requirement
// cargo test --package constitution

#[cfg(test)]
mod tests {
    use crate::{enforce, Article, SovereignError};
    use crate::articles::ConstitutionGuard;

    #[test]
    fn test_article_i_passes_when_condition_true() {
        assert!(enforce(Article::I, true).is_ok());
    }

    #[test]
    fn test_article_ii_fails_on_violation() {
        let result = enforce(Article::II, false);
        assert!(result.is_err());
        match result.unwrap_err() {
            SovereignError::ArticleViolation { article, .. } => {
                assert_eq!(article, Article::II);
            }
            _ => panic!("Expected ArticleViolation"),
        }
    }

    #[test]
    fn test_error_message_contains_article() {
        let err = enforce(Article::IX, false).unwrap_err();
        assert!(err.to_string().contains("IX"));
    }

    #[test]
    fn test_no_hardcoded_secrets_clean() {
        let result = ConstitutionGuard::verify_no_hardcoded_secrets("some-config-value");
        assert!(result.is_ok());
    }

    #[test]
    fn test_no_hardcoded_secrets_detects_aws_key() {
        let result = ConstitutionGuard::verify_no_hardcoded_secrets("AKIAIOSFODNN7EXAMPLE");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), SovereignError::ArticleViolation { article: Article::II, .. }));
    }

    #[test]
    fn test_no_hardcoded_secrets_detects_sk_key() {
        let result = ConstitutionGuard::verify_no_hardcoded_secrets("sk-proj-abcdef123456");
        assert!(result.is_err());
    }

    #[test]
    fn test_sovereign_error_no_panic() {
        // Article II — Zero-Trace Mandate: constitution violations return Err, never panic
        // This test ensures SovereignError is a proper Result type
        let violations = vec![
            enforce(Article::I, false),
            enforce(Article::V, false),
            enforce(Article::IX, false),
        ];
        for v in violations {
            assert!(v.is_err(), "Expected Err, not panic");
        }
    }

    #[test]
    fn test_all_articles_display() {
        use crate::Article;
        let articles = [
            Article::I, Article::II, Article::III, Article::IV, Article::V,
            Article::VI, Article::VII, Article::VIII, Article::IX,
        ];
        for a in articles {
            let s = format!("{a}");
            assert!(!s.is_empty());
        }
    }
}
