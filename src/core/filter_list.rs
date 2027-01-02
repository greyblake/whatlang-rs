use crate::Lang;
use std::borrow::Cow;

#[cfg_attr(feature = "arbitrary", derive(::arbitrary::Arbitrary))]
#[derive(Debug, Clone, Default)]
pub enum FilterList {
    #[default]
    All,
    Allow(Vec<Lang>),
    Deny(Vec<Lang>),
}

impl FilterList {
    #[cfg(feature = "dev")]
    pub fn all() -> Self {
        Self::All
    }

    pub fn allow(allowlist: Vec<Lang>) -> Self {
        Self::Allow(allowlist)
    }

    pub fn deny(denylist: Vec<Lang>) -> Self {
        Self::Deny(denylist)
    }

    pub fn is_allowed(&self, lang: Lang) -> bool {
        match self {
            Self::All => true,
            Self::Allow(allowlist) => allowlist.contains(&lang),
            Self::Deny(denylist) => !denylist.contains(&lang),
        }
    }

    /// Returns only the allowed languages, in the same order.
    pub(crate) fn filter<'a>(&self, langs: &'a [Lang]) -> Cow<'a, [Lang]> {
        if let Self::All = self {
            return Cow::Borrowed(langs);
        }
        let mut allowed = Vec::with_capacity(langs.len());
        allowed.extend(langs.iter().filter(|&&lang| self.is_allowed(lang)));
        Cow::Owned(allowed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(feature = "dev")]
    fn test_all() {
        let list = FilterList::all();
        assert!(list.is_allowed(Lang::Epo));
    }

    #[test]
    fn test_only() {
        let list = FilterList::allow(vec![Lang::Rus, Lang::Ukr]);

        assert!(!list.is_allowed(Lang::Epo));
        assert!(!list.is_allowed(Lang::Eng));

        assert!(list.is_allowed(Lang::Rus));
        assert!(list.is_allowed(Lang::Ukr));
    }

    #[test]
    fn test_except() {
        let list = FilterList::deny(vec![Lang::Rus, Lang::Ukr]);

        assert!(list.is_allowed(Lang::Epo));
        assert!(list.is_allowed(Lang::Eng));

        assert!(!list.is_allowed(Lang::Rus));
        assert!(!list.is_allowed(Lang::Ukr));
    }

    #[test]
    fn test_filter() {
        let langs = [Lang::Rus, Lang::Eng, Lang::Ukr, Lang::Epo];
        let some = vec![Lang::Epo, Lang::Rus, Lang::Deu];

        assert_eq!(*FilterList::All.filter(&langs), langs);
        assert_eq!(
            *FilterList::allow(some.clone()).filter(&langs),
            [Lang::Rus, Lang::Epo]
        );
        assert_eq!(
            *FilterList::deny(some).filter(&langs),
            [Lang::Eng, Lang::Ukr]
        );
    }
}
