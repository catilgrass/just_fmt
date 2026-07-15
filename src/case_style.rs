use crate::cases::{
    CamelCase, DotCase, KebabCase, LowerCase, NamingCase, PascalCase, SnakeCase, TitleCase,
    UpperCase,
};

/// A utility struct for converting strings between various case styles.
///
/// `CaseFormatter` takes an input string and splits it into words based on
/// word boundaries (spaces, underscores, hyphens, dots, commas, and case changes
/// like camelCase/PascalCase transitions). It then provides methods to
/// reassemble these words into different case formats such as camelCase,
/// PascalCase, snake_case, kebab-case, and more.
///
/// # Examples
///
/// ```
/// # use just_fmt::CaseFormatter;
/// let formatter = CaseFormatter::from("hello_world");
/// assert_eq!(formatter.to_camel_case(), "helloWorld");
/// assert_eq!(formatter.to_pascal_case(), "HelloWorld");
/// assert_eq!(formatter.to_snake_case(), "hello_world");
/// assert_eq!(formatter.to_kebab_case(), "hello-world");
/// ```
pub struct CaseFormatter {
    /// The list of words extracted from the original input string.
    ///
    /// Each element represents a single word, stored in lowercase form,
    /// ready to be reassembled into the desired case style.
    content: Vec<String>,
}

impl From<String> for CaseFormatter {
    fn from(value: String) -> Self {
        Self {
            content: str_split(value),
        }
    }
}

impl From<&String> for CaseFormatter {
    fn from(value: &String) -> Self {
        Self {
            content: str_split(value.clone()),
        }
    }
}

impl From<&str> for CaseFormatter {
    fn from(value: &str) -> Self {
        Self {
            content: str_split(value.to_string()),
        }
    }
}

/// Split the string into segments for conversion
fn str_split(input: String) -> Vec<String> {
    let mut result = String::new();
    let mut prev_space = false;

    for c in input.chars() {
        match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' => {
                result.push(c);
                prev_space = false;
            }
            '_' | ',' | '.' | '-' | ' ' if !prev_space => {
                result.push(' ');
                prev_space = true;
            }
            _ => {}
        }
    }

    let mut processed = String::new();
    let mut chars = result.chars().peekable();

    while let Some(c) = chars.next() {
        processed.push(c);

        // Detect case boundaries:
        // when the current character is lowercase and the next is uppercase (e.g., "bre[wC]offee")
        // Treat as a word boundary in PascalCase or camelCase, insert a space
        if let Some(&next) = chars.peek()
            && c.is_lowercase()
            && next.is_uppercase()
        {
            processed.push(' ');
        }
    }

    processed
        .to_lowercase()
        .split_whitespace()
        .map(|s| s.to_string())
        .collect()
}

impl CaseFormatter {
    /// Build a string in the specified naming case.
    ///
    /// This method allows you to convert the stored words into any case style
    /// by specifying a type that implements the [`NamingCase`] trait.
    ///
    /// # Type Parameters
    ///
    /// * `N` - The naming case to apply (e.g., [`CamelCase`], [`PascalCase`], [`SnakeCase`]).
    ///
    /// # Returns
    ///
    /// A `String` formatted according to the specified naming case.
    ///
    /// # Examples
    ///
    /// ```
    /// # use just_fmt::CaseFormatter;
    /// # use just_fmt::cases::{CamelCase, SnakeCase};
    /// let formatter = CaseFormatter::from("hello_world");
    /// assert_eq!(formatter.build::<CamelCase>(), "helloWorld");
    /// assert_eq!(formatter.build::<SnakeCase>(), "hello_world");
    /// ```
    pub fn build<N>(&self) -> String
    where
        N: NamingCase,
    {
        N::build(&self.content)
    }

    /// Convert to camelCase format (brewCoffee)
    ///
    /// # Examples
    ///
    /// ```
    /// # use just_fmt::CaseFormatter;
    /// let processor = CaseFormatter::from("brew_coffee");
    /// assert_eq!(processor.to_camel_case(), "brewCoffee");
    /// ```
    pub fn to_camel_case(&self) -> String {
        self.build::<CamelCase>()
    }

    /// Convert to PascalCase format (BrewCoffee)
    ///
    /// # Examples
    ///
    /// ```
    /// # use just_fmt::CaseFormatter;
    /// let processor = CaseFormatter::from("brew_coffee");
    /// assert_eq!(processor.to_pascal_case(), "BrewCoffee");
    /// ```
    pub fn to_pascal_case(&self) -> String {
        self.build::<PascalCase>()
    }

    /// Convert to kebab-case format (brew-coffee)
    ///
    /// # Examples
    ///
    /// ```
    /// # use just_fmt::CaseFormatter;
    /// let processor = CaseFormatter::from("brew_coffee");
    /// assert_eq!(processor.to_kebab_case(), "brew-coffee");
    /// ```
    pub fn to_kebab_case(&self) -> String {
        self.build::<KebabCase>()
    }

    /// Convert to snake_case format (brew_coffee)
    ///
    /// # Examples
    ///
    /// ```
    /// # use just_fmt::CaseFormatter;
    /// let processor = CaseFormatter::from("brewCoffee");
    /// assert_eq!(processor.to_snake_case(), "brew_coffee");
    /// ```
    pub fn to_snake_case(&self) -> String {
        self.build::<SnakeCase>()
    }

    /// Convert to dot.case format (brew.coffee)
    ///
    /// # Examples
    ///
    /// ```
    /// # use just_fmt::CaseFormatter;
    /// let processor = CaseFormatter::from("brew_coffee");
    /// assert_eq!(processor.to_dot_case(), "brew.coffee");
    /// ```
    pub fn to_dot_case(&self) -> String {
        self.build::<DotCase>()
    }

    /// Convert to Title Case format (Brew Coffee)
    ///
    /// # Examples
    ///
    /// ```
    /// # use just_fmt::CaseFormatter;
    /// let processor = CaseFormatter::from("brew_coffee");
    /// assert_eq!(processor.to_title_case(), "Brew Coffee");
    /// ```
    pub fn to_title_case(&self) -> String {
        self.build::<TitleCase>()
    }

    /// Convert to lower case format (brew coffee)
    ///
    /// # Examples
    ///
    /// ```
    /// # use just_fmt::CaseFormatter;
    /// let processor = CaseFormatter::from("BREW COFFEE");
    /// assert_eq!(processor.to_lower_case(), "brew coffee");
    /// ```
    pub fn to_lower_case(&self) -> String {
        self.build::<LowerCase>()
    }

    /// Convert to UPPER CASE format (BREW COFFEE)
    ///
    /// # Examples
    ///
    /// ```
    /// # use just_fmt::CaseFormatter;
    /// let processor = CaseFormatter::from("brew coffee");
    /// assert_eq!(processor.to_upper_case(), "BREW COFFEE");
    /// ```
    pub fn to_upper_case(&self) -> String {
        self.build::<UpperCase>()
    }
}

/// The `cases` module provides naming case definitions for string case conversion.
///
/// This module defines the [`NamingCase`] trait, which serves as the foundation for
/// converting a list of words (extracted by [`CaseFormatter`](crate::CaseFormatter))
/// into various naming conventions. Each struct in this module implements [`NamingCase`]
/// to produce a specific case style such as camelCase, PascalCase, snake_case, etc.
///
/// # Available Cases
///
/// | Struct | Case | Example |
/// |--------|------|---------|
/// | [`CamelCase`] | camelCase | `brewCoffee` |
/// | [`PascalCase`] | PascalCase | `BrewCoffee` |
/// | [`SnakeCase`] | snake_case | `brew_coffee` |
/// | [`KebabCase`] | kebab-case | `brew-coffee` |
/// | [`DotCase`] | dot.case | `brew.coffee` |
/// | [`TitleCase`] | Title Case | `Brew Coffee` |
/// | [`LowerCase`] | lower case | `brew coffee` |
/// | [`UpperCase`] | UPPER CASE | `BREW COFFEE` |
///
/// # Custom Cases
///
/// You can define your own naming case by implementing the [`NamingCase`] trait for
/// a custom struct.
pub mod cases {
    /// A trait for defining custom naming case conversions.
    ///
    /// Implement this trait to define how a list of words (extracted from a string)
    /// should be combined into a specific naming convention. Each implementor
    /// specifies how the words are joined and transformed (e.g., capitalization,
    /// separators).
    pub trait NamingCase {
        /// Builds a named case string from a slice of words.
        fn build(raw: &[String]) -> String;
    }

    /// A naming case that converts to `camelCase` format.
    ///
    /// # Examples
    ///
    /// ```
    /// # use just_fmt::CaseFormatter;
    /// # use just_fmt::cases::CamelCase;
    /// let result = CaseFormatter::from("brew_coffee").build::<CamelCase>();
    /// assert_eq!(result, "brewCoffee");
    /// ```
    pub struct CamelCase;

    impl NamingCase for CamelCase {
        fn build(raw: &[String]) -> String {
            let mut result = String::new();
            for (i, word) in raw.iter().enumerate() {
                if i == 0 {
                    result.push_str(&word.to_lowercase());
                } else {
                    let mut chars = word.chars();
                    if let Some(first) = chars.next() {
                        result.push_str(&first.to_uppercase().collect::<String>());
                        result.push_str(&chars.collect::<String>().to_lowercase());
                    }
                }
            }
            result
        }
    }

    /// A naming case that converts to `PascalCase` format.
    ///
    /// # Examples
    ///
    /// ```
    /// # use just_fmt::CaseFormatter;
    /// # use just_fmt::cases::PascalCase;
    /// let result = CaseFormatter::from("brew_coffee").build::<PascalCase>();
    /// assert_eq!(result, "BrewCoffee");
    /// ```
    pub struct PascalCase;

    impl NamingCase for PascalCase {
        fn build(raw: &[String]) -> String {
            let mut result = String::new();
            for word in raw {
                let mut chars = word.chars();
                if let Some(first) = chars.next() {
                    result.push_str(&first.to_uppercase().collect::<String>());
                    result.push_str(&chars.collect::<String>().to_lowercase());
                }
            }
            result
        }
    }

    /// A naming case that converts to `snake_case` format.
    ///
    /// # Examples
    ///
    /// ```
    /// # use just_fmt::CaseFormatter;
    /// # use just_fmt::cases::SnakeCase;
    /// let result = CaseFormatter::from("brewCoffee").build::<SnakeCase>();
    /// assert_eq!(result, "brew_coffee");
    /// ```
    pub struct SnakeCase;

    impl NamingCase for SnakeCase {
        fn build(raw: &[String]) -> String {
            raw.join("_").to_lowercase()
        }
    }

    /// A naming case that converts to `kebab-case` format.
    ///
    /// # Examples
    ///
    /// ```
    /// # use just_fmt::CaseFormatter;
    /// # use just_fmt::cases::KebabCase;
    /// let result = CaseFormatter::from("brew_coffee").build::<KebabCase>();
    /// assert_eq!(result, "brew-coffee");
    /// ```
    pub struct KebabCase;

    impl NamingCase for KebabCase {
        fn build(raw: &[String]) -> String {
            raw.join("-").to_lowercase()
        }
    }

    /// A naming case that converts to `dot.case` format.
    ///
    /// # Examples
    ///
    /// ```
    /// # use just_fmt::CaseFormatter;
    /// # use just_fmt::cases::DotCase;
    /// let result = CaseFormatter::from("brew_coffee").build::<DotCase>();
    /// assert_eq!(result, "brew.coffee");
    /// ```
    pub struct DotCase;

    impl NamingCase for DotCase {
        fn build(raw: &[String]) -> String {
            raw.join(".").to_lowercase()
        }
    }

    /// A naming case that converts to `Title Case` format.
    ///
    /// # Examples
    ///
    /// ```
    /// # use just_fmt::CaseFormatter;
    /// # use just_fmt::cases::TitleCase;
    /// let result = CaseFormatter::from("brew_coffee").build::<TitleCase>();
    /// assert_eq!(result, "Brew Coffee");
    /// ```
    pub struct TitleCase;

    impl NamingCase for TitleCase {
        fn build(raw: &[String]) -> String {
            let mut result = String::new();
            for word in raw {
                let mut chars = word.chars();
                if let Some(first) = chars.next() {
                    result.push_str(&first.to_uppercase().collect::<String>());
                    result.push_str(&chars.collect::<String>().to_lowercase());
                }
                result.push(' ');
            }
            result.pop();
            result
        }
    }

    /// A naming case that converts to `lower case` format.
    ///
    /// # Examples
    ///
    /// ```
    /// # use just_fmt::CaseFormatter;
    /// # use just_fmt::cases::LowerCase;
    /// let result = CaseFormatter::from("BREW COFFEE").build::<LowerCase>();
    /// assert_eq!(result, "brew coffee");
    /// ```
    pub struct LowerCase;

    impl NamingCase for LowerCase {
        fn build(raw: &[String]) -> String {
            raw.join(" ").to_lowercase()
        }
    }

    /// A naming case that converts to `UPPER CASE` format.
    ///
    /// # Examples
    ///
    /// ```
    /// # use just_fmt::CaseFormatter;
    /// # use just_fmt::cases::UpperCase;
    /// let result = CaseFormatter::from("brew coffee").build::<UpperCase>();
    /// assert_eq!(result, "BREW COFFEE");
    /// ```
    pub struct UpperCase;

    impl NamingCase for UpperCase {
        fn build(raw: &[String]) -> String {
            raw.join(" ").to_uppercase()
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::case_style::CaseFormatter;

    #[test]
    fn test_processer() {
        let test_cases = vec![
            ("brew_coffee", "brewCoffee"),
            ("brew, coffee", "brewCoffee"),
            ("brew-coffee", "brewCoffee"),
            ("Brew.Coffee", "brewCoffee"),
            ("bRewCofFee", "bRewCofFee"),
            ("brewCoffee", "brewCoffee"),
            ("b&rewCoffee", "brewCoffee"),
            ("BrewCoffee", "brewCoffee"),
            ("brew.coffee", "brewCoffee"),
            ("Brew_Coffee", "brewCoffee"),
            ("BREW COFFEE", "brewCoffee"),
        ];

        for (input, expected) in test_cases {
            let processor = CaseFormatter::from(input);
            assert_eq!(
                processor.to_camel_case(),
                expected,
                "Failed for input: '{}'",
                input
            );
        }
    }

    #[test]
    fn test_conversions() {
        let processor = CaseFormatter::from("brewCoffee");

        assert_eq!(processor.to_upper_case(), "BREW COFFEE");
        assert_eq!(processor.to_lower_case(), "brew coffee");
        assert_eq!(processor.to_title_case(), "Brew Coffee");
        assert_eq!(processor.to_dot_case(), "brew.coffee");
        assert_eq!(processor.to_snake_case(), "brew_coffee");
        assert_eq!(processor.to_kebab_case(), "brew-coffee");
        assert_eq!(processor.to_pascal_case(), "BrewCoffee");
        assert_eq!(processor.to_camel_case(), "brewCoffee");
    }
}

/// Convert to camelCase format (brewCoffee)
///
/// # Examples
///
/// ```
/// # use just_fmt::camel_case;
/// assert_eq!(camel_case!("brew_coffee"), "brewCoffee");
/// ```
#[macro_export]
macro_rules! camel_case {
    ($input:expr) => {{
        use just_fmt::CaseFormatter;
        CaseFormatter::from($input).to_camel_case()
    }};
}

/// Convert to UPPER CASE format (BREW COFFEE)
///
/// # Examples
///
/// ```
/// # use just_fmt::upper_case;
/// assert_eq!(upper_case!("brew coffee"), "BREW COFFEE");
/// ```
#[macro_export]
macro_rules! upper_case {
    ($input:expr) => {{
        use just_fmt::CaseFormatter;
        CaseFormatter::from($input).to_upper_case()
    }};
}

/// Convert to lower case format (brew coffee)
///
/// # Examples
///
/// ```
/// # use just_fmt::lower_case;
/// assert_eq!(lower_case!("BREW COFFEE"), "brew coffee");
/// ```
#[macro_export]
macro_rules! lower_case {
    ($input:expr) => {{
        use just_fmt::CaseFormatter;
        CaseFormatter::from($input).to_lower_case()
    }};
}

/// Convert to Title Case format (Brew Coffee)
///
/// # Examples
///
/// ```
/// # use just_fmt::title_case;
/// assert_eq!(title_case!("brew_coffee"), "Brew Coffee");
/// ```
#[macro_export]
macro_rules! title_case {
    ($input:expr) => {{
        use just_fmt::CaseFormatter;
        CaseFormatter::from($input).to_title_case()
    }};
}

/// Convert to dot.case format (brew.coffee)
///
/// # Examples
///
/// ```
/// # use just_fmt::dot_case;
/// assert_eq!(dot_case!("brew_coffee"), "brew.coffee");
/// ```
#[macro_export]
macro_rules! dot_case {
    ($input:expr) => {{
        use just_fmt::CaseFormatter;
        CaseFormatter::from($input).to_dot_case()
    }};
}

/// Convert to snake_case format (brew_coffee)
///
/// # Examples
///
/// ```
/// # use just_fmt::snake_case;
/// assert_eq!(snake_case!("brewCoffee"), "brew_coffee");
/// ```
#[macro_export]
macro_rules! snake_case {
    ($input:expr) => {{
        use just_fmt::CaseFormatter;
        CaseFormatter::from($input).to_snake_case()
    }};
}

/// Convert to kebab-case format (brew-coffee)
///
/// # Examples
///
/// ```
/// # use just_fmt::kebab_case;
/// assert_eq!(kebab_case!("brew_coffee"), "brew-coffee");
/// ```
#[macro_export]
macro_rules! kebab_case {
    ($input:expr) => {{
        use just_fmt::CaseFormatter;
        CaseFormatter::from($input).to_kebab_case()
    }};
}

/// Convert to PascalCase format (BrewCoffee)
///
/// # Examples
///
/// ```
/// # use just_fmt::pascal_case;
/// assert_eq!(pascal_case!("brew_coffee"), "BrewCoffee");
/// ```
#[macro_export]
macro_rules! pascal_case {
    ($input:expr) => {{
        use just_fmt::CaseFormatter;
        CaseFormatter::from($input).to_pascal_case()
    }};
}

/// Convert a string to a custom case style using a specified [`NamingCase`] type.
///
/// This macro allows you to specify both the naming case type and the input string,
/// providing a shorthand for `CaseFormatter::from(input).build::<N>()`.
///
/// # Examples
///
/// ```
/// # use just_fmt::cases::{CamelCase, SnakeCase, PascalCase};
/// # use just_fmt::custom_case;
/// assert_eq!(custom_case!(CamelCase, "brew_coffee"), "brewCoffee");
/// assert_eq!(custom_case!(SnakeCase, "brewCoffee"), "brew_coffee");
/// assert_eq!(custom_case!(PascalCase, "brew_coffee"), "BrewCoffee");
/// ```
#[macro_export]
macro_rules! custom_case {
    ($case:ty, $input:expr) => {{
        use just_fmt::CaseFormatter;
        CaseFormatter::from($input).build::<$case>()
    }};
}
