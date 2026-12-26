//! One locale for both APIs, which write it differently.

use crate::Error;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Locale {
    /// `en_US`, for the VIM login.
    pub vim: String,
    /// `en-US`, for `Accept-Language`.
    pub http: String,
    /// Set by the application, so not our default.
    pub explicit: bool,
}

impl Default for Locale {
    fn default() -> Self {
        Self {
            vim: "en_US".into(),
            http: "en-US".into(),
            explicit: false,
        }
    }
}

impl Locale {
    /// Two letters, optionally `_` or `-` and two more. Corrects the case.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let two_letters = |s: &str| s.len() == 2 && s.bytes().all(|b| b.is_ascii_alphabetic());
        let (language, country) = match text.split_once(['_', '-']) {
            Some((language, country)) => (language, Some(country)),
            None => (text, None),
        };
        if !two_letters(language) || !country.is_none_or(two_letters) {
            return Err(Error::Argument {
                name: "locale",
                reason: "locale must look like en, en_US or en-US",
            });
        }
        let language = language.to_ascii_lowercase();
        let join = |separator: &str| match country {
            Some(country) => format!("{language}{separator}{}", country.to_ascii_uppercase()),
            None => language.clone(),
        };
        Ok(Self {
            vim: join("_"),
            http: join("-"),
            explicit: true,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_both_forms_and_corrects_the_case() {
        for (text, vim, http) in [
            ("en", "en", "en"),
            ("DE", "de", "de"),
            ("en_US", "en_US", "en-US"),
            ("zh-tw", "zh_TW", "zh-TW"),
        ] {
            let locale = Locale::parse(text).unwrap();
            assert_eq!((&*locale.vim, &*locale.http), (vim, http));
            assert!(locale.explicit);
        }
        for text in [
            "", "e", "eng", "en_", "en_USA", "en US", "en-US-x", "é", "e1",
        ] {
            let result = Locale::parse(text);
            assert!(
                matches!(result, Err(Error::Argument { name: "locale", .. })),
                "{text:?}"
            );
        }
    }
}
