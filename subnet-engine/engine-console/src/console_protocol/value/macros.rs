#[macro_export]
macro_rules! record {
    {$($col:expr => $val:expr),* $(,)?} => {
        $crate::_protocol::Record::from_iter(::std::vec![ $(
            (::std::string::String::from($col), $val)
        ),* ])
    };
}

/// Helper for constructing [Value::Record] instances for use in tests and
/// [Example](crate::_protocol::Example)s
/// ```
/// # use crate::_protocol::_protocol::{Value, test_record, record};
/// let test = test_record! {
///     "a" => "foo",
///     "b" => 42,
///     "c" => [1, 2, 3],
/// };
///
/// let expected = Value::test_record(record! {
///     "a" => Value::test_string("foo"),
///     "b" => Value::test_int(42),
///     "c" => Value::test_list(vec![
///         Value::test_int(1),
///         Value::test_int(2),
///         Value::test_int(3),
///     ]),
/// });
///
/// assert_eq!(test, expected);
/// ```
#[macro_export]
macro_rules! test_record {
    {$($col:expr => $val:expr),* $(,)?} => {
        $crate::_protocol::Value::test_record($crate::_protocol::record! { $(
            $col => $crate::_protocol::IntoValue::into_value($val, $crate::_protocol::Span::test_data())
        ),* })
    };
}

#[doc(hidden)]
pub const fn count_helper<const N: usize>(_: [(); N]) -> usize {
    N
}

/// Helper for constructing table (list of records) values for use in tests and
/// [Example](crate::_protocol::Example)s
/// ```
/// # use crate::_protocol::_protocol::{Value, test_table, test_record, record};
/// let test = test_table![
///     ["a", "b", "c"];
///     [1, 2, 3],
///     [4, 5, 6],
/// ];
///
/// let expected = Value::test_list(vec![
///     test_record! {"a" => 1, "b" => 2, "c" => 3},
///     test_record! {"a" => 4, "b" => 5, "c" => 6},
/// ]);
///
/// assert_eq!(test, expected);
/// ```
#[macro_export]
macro_rules! test_table {
    (@replace_expr $_t:tt $sub:expr) => { $sub };
    (@count_tts $($smth:tt)*) => {
        $crate::_protocol::macros::count_helper([$($crate::_protocol::test_table!(@replace_expr $smth ())),*])
    };
    [[$($col:expr),+ $(,)?]; $([$($val:expr),+ $(,)?]),+ $(,)?] => {{
        const COLUMNS: usize = $crate::_protocol::test_table!(@count_tts $($col)+);
        let columns: ::std::vec::Vec<::std::string::String> = ::std::vec![$($col.into()),+];
        let rows = vec![ $(
            {
                const ROW_ITEMS: usize = $crate::_protocol::test_table!(@count_tts $($val)+);
                const _: () = assert!(ROW_ITEMS == COLUMNS) ;
                $crate::_protocol::Value::test_record($crate::_protocol::Record::from_raw_cols_vals(
                    columns.clone(),
                    ::std::vec![ $(
                        $crate::_protocol::IntoValue::into_value($val, $crate::_protocol::Span::test_data())
                    ),+ ],
                    $crate::_protocol::Span::test_data(),
                    $crate::_protocol::Span::test_data(),
                ).expect("Number of columns and rows should be equal"))
            }
        ),+ ];
        $crate::_protocol::Value::test_list(rows)
    }};
}

/// Helper macro for constructing [`Value::List`] instances for use in tests and
/// [Examples](crate::_protocol::Example)s.
///
/// ```
/// # use crate::_protocol::_protocol::*;
/// #
/// let test = test_list![
///     "abc",
///     42,
///     true,
/// ];
///
/// let expected = Value::test_list(vec![
///     Value::test_string("abc"),
///     Value::test_int(42),
///     Value::test_bool(true),
/// ]);
///
/// assert_eq!(test, expected);
/// ```
#[macro_export]
macro_rules! test_list {
    [$($entry:expr),* $(,)?] => {
        $crate::_protocol::Value::test_list(::std::vec![
            $($crate::_protocol::IntoValue::into_value($entry, $crate::_protocol::Span::test_data())),*
        ])
    };
}

/// Helper macro for constructing [`Value`] instances for use in tests and
/// [Examples](crate::_protocol::Example)s.
///
/// Can be used to create simple scalar values with anything implementing
/// [IntoValue](crate::_protocol::IntoValue):
/// ```
/// # use crate::_protocol::_protocol::*;
/// assert_eq!(test_value!(42),   Value::test_int(42));
/// assert_eq!(test_value!(true), Value::test_bool(true));
/// assert_eq!(test_value!(()),   Value::test_nothing());
/// ```
///
/// Can be used in place of [`test_list!`]:
/// ```
/// # use crate::_protocol::_protocol::*;
/// let test =   test_value!(["abc", 42, true]);
/// let expected = test_list!["abc", 42, true];
/// assert_eq!(test, expected);
/// ```
///
/// Can be used in place of [`test_record!`], with some differences:
/// - instead of fat arrows (`=>`), colons are used (`:`).
/// - keys can be bare identifiers in addition to string literals and variables.
///   (to use the value of an existing variable, wrap it in parentheses)
/// ```
/// # use crate::_protocol::_protocol::*;
/// let key_in_var = "foo";
/// let test = test_value!({
///     a: 1,
///     "b": 2,
///     (key_in_var): "bar",
/// });
/// let expected = test_record! {
///     "a" => 1,
///     "b" => 2,
///     "foo" => "bar",
/// };
/// assert_eq!(test, expected);
/// ```
///
/// The most important feature of [`test_value!`] is that it works recursively for all values.
/// That makes it very powerful for constructing complex and nested values:
/// ```
/// # use crate::_protocol::_protocol::*;
/// let test = test_value!({
///     a: 1,
///     b: {
///         c: 2,
///         d: ["e", "f", {g: 3}],
///     },
/// });
/// let expected = test_record! {
///     "a" => 1,
///     "b" => test_record! {
///         "c" => 2,
///         "d" => test_list! ["e", "f", test_record! { "g" => 3 } ],
///     },
/// };
/// assert_eq!(test, expected);
/// ```
#[macro_export]
macro_rules! test_value {
    (@recur, [$($item:tt),* $(,)?]) => {
        $crate::_protocol::test_list![$(
            $crate::_protocol::test_value!(@recur, $item)
        ),*]
    };
    (@recur, {$($col:tt : $val:tt),* $(,)?}) => {
        $crate::_protocol::test_record! { $(
            $crate::_protocol::test_value!(@col, $col) => $crate::_protocol::test_value!(@recur, $val)
        ),* }
    };
    (@recur, $val:expr) => { $val };

    (@col, $col:ident) => { stringify!($col) };
    (@col, $col:expr) => { $col };

    // top level calls
    ([$($item:tt),* $(,)?]) => { $crate::_protocol::test_value!(@recur, [$($item),*]) };
    ({$($col:tt : $val:tt),* $(,)?}) => { $crate::_protocol::test_value!(@recur, {$($col : $val),*}) };
    ($val:expr) => { $crate::_protocol::IntoValue::into_value($val, $crate::_protocol::Span::test_data()) };
}

