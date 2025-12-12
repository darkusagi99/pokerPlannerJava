// Common helper macros for finding items inside in-memory stores
// These macros reduce repetition of iter().find(...) patterns across handlers.

#[macro_export]
macro_rules! find_in_store {
    // Immutable find, returns Option<&T>
    ($store:expr, $field:ident == $value:expr) => {
        $store.iter().find(|item| item.$field == $value)
    };
    // Immutable find with cloned result, returns Option<T> (requires T: Clone)
    ($store:expr, $field:ident == $value:expr, cloned) => {
        $store.iter().find(|item| item.$field == $value).cloned()
    };
}

#[macro_export]
macro_rules! find_in_store_mut {
    // Mutable find, returns Option<&mut T>
    ($store:expr, $field:ident == $value:expr) => {
        $store.iter_mut().find(|item| item.$field == $value)
    };
}
