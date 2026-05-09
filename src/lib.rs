use std::vec;

/// Represents a parser item which can be manipulated by the Parser trait.
///
/// We can think of 3 ways this could be used:
/// A parser that has no error:
/// ```rust
/// struct MyParserItem;
/// impl ParserItem for MyParserItem {
///     type Error = !;
///     type Output = Self;
///
///     fn is_err(&self) -> bool { false }
///
///     fn into_output(self) -> Result<Self::Output, Self::Error> { Ok(self) }
/// }
/// ```
pub trait ParserItem: Sized {
    /// The output of the parser. e.g. `MyExpression`, `MyAST`, etc.
    type Output;
    /// The error type of the parser. e.g. `String`, `MyCustomError`, etc.
    type Error;

    /// Indicate if the current item represent an error
    fn is_err(&self) -> bool;

    /// # Returns
    /// If `self.is_err` return `false`, Returns the `Ok` variant
    /// # Errors
    /// If `self.is_err` returns `true`, Returns the `Err` variants
    fn into_output(self) -> Result<Self::Output, Self::Error>;
}

pub trait Parser: ParserItem {
    /// Usually in
    ///  most case `Item` is `Self`, but it can be something else if the parser is a wrapper around another parser.
    type Item: ParserItem;

    #[must_use]
    fn from_item(item: Self::Item) -> Self;
    #[must_use]
    fn make_sequence(self, other: Self::Item) -> Self;

    /// If `self` is not an error, chain it with the item that would be outputed but the `other` function
    ///
    /// This function does not check if the output of `other()` is an error.
    /// This allow for handling the error with the context of previous success
    #[must_use]
    fn then(self, other: impl FnOnce() -> Self::Item) -> Self {
        if self.is_err()
        {
            self
        }
        else
        {
            self.make_sequence(other())
        }
    }

    #[must_use]
    fn then_ignore(
        mut self,
        other: impl FnOnce(&mut Self) -> Self::Item,
        on_error: impl FnOnce(Self, &mut Self::Item),
    ) -> Self {
        if !self.is_err()
        {
            let mut other = other(&mut self);
            if other.is_err()
            {
                on_error(self, &mut other);
                return Self::from_item(other);
            }
        }
        self
    }

    #[must_use]
    fn ignore_then(self, other: impl FnOnce(Self) -> Self::Item) -> Self {
        if self.is_err()
        {
            self
        }
        else
        {
            Self::from_item(other(self))
        }
    }

    #[must_use]
    fn or(self, other: impl FnOnce(Self) -> Self) -> Self {
        if self.is_err() { other(self) } else { self }
    }

    #[must_use]
    fn map(self, f: impl FnOnce(Self) -> Self::Item) -> Self {
        if self.is_err() { self } else { Self::from_item(f(self)) }
    }
}

impl<T: ParserItem> ParserItem for Vec<T> {
    type Error = T::Error;
    type Output = T::Output;

    fn is_err(&self) -> bool { self.iter().any(ParserItem::is_err) }

    fn into_output(self) -> Result<Self::Output, Self::Error> {
        if !self.len() == 1
        {
            panic!("Expected exactly one item, but found {}", self.len());
        }
        else
        {
            self.into_iter().next().unwrap().into_output()
        }
    }
}

impl<T: Parser> Parser for Vec<T> {
    type Item = T;

    fn make_sequence(mut self, other: Self::Item) -> Self {
        self.push(other);
        self
    }

    fn from_item(item: Self::Item) -> Self { vec![item] }
}
