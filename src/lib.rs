use std::{
    cell::{Cell, OnceCell, UnsafeCell},
    rc::Rc,
    sync::Arc,
};

pub trait RefInto<T> {
    fn ref_into(self) -> T;
}

pub trait RefFrom<T> {
    fn ref_from(value: T) -> Self;
}

impl<T, U> RefInto<U> for T
where
    U: RefFrom<T>,
{
    fn ref_into(self) -> U {
        U::ref_from(self)
    }
}

impl<T> RefFrom<T> for T {
    #[inline(always)]
    fn ref_from(value: T) -> Self {
        value
    }
}

impl<T> RefFrom<T> for Option<T> {
    #[inline(always)]
    fn ref_from(value: T) -> Self {
        Some(value)
    }
}

impl<T> RefFrom<&T> for T
where
    T: Clone,
{
    #[inline(always)]
    fn ref_from(value: &T) -> Self {
        value.clone()
    }
}

impl<T> RefFrom<&T> for Option<T>
where
    T: Clone,
{
    #[inline(always)]
    fn ref_from(value: &T) -> Self {
        Some(value.clone())
    }
}

impl<T> RefFrom<&mut T> for T
where
    T: Clone,
{
    #[inline(always)]
    fn ref_from(value: &mut T) -> Self {
        value.clone()
    }
}

impl<T> RefFrom<&mut T> for Option<T>
where
    T: Clone,
{
    #[inline(always)]
    fn ref_from(value: &mut T) -> Self {
        Some(value.clone())
    }
}

impl<T> RefFrom<Arc<T>> for Option<T> {
    #[inline(always)]
    fn ref_from(value: Arc<T>) -> Self {
        Arc::into_inner(value)
    }
}

impl<T> RefFrom<Rc<T>> for Option<T> {
    #[inline(always)]
    fn ref_from(value: Rc<T>) -> Self {
        Rc::into_inner(value)
    }
}

impl<T> RefFrom<Arc<T>> for T
where
    T: Clone,
{
    #[inline(always)]
    fn ref_from(value: Arc<T>) -> Self {
        Arc::unwrap_or_clone(value)
    }
}

impl<T> RefFrom<Rc<T>> for T
where
    T: Clone,
{
    #[inline(always)]
    fn ref_from(value: Rc<T>) -> Self {
        Rc::unwrap_or_clone(value)
    }
}

impl<T> RefFrom<OnceCell<T>> for Option<T> {
    #[inline(always)]
    fn ref_from(value: OnceCell<T>) -> Self {
        value.into_inner()
    }
}

impl<T> RefFrom<&mut OnceCell<T>> for Option<T> {
    #[inline(always)]
    fn ref_from(value: &mut OnceCell<T>) -> Self {
        value.take()
    }
}

impl<T> RefFrom<UnsafeCell<T>> for T {
    #[inline(always)]
    fn ref_from(value: UnsafeCell<T>) -> Self {
        value.into_inner()
    }
}

impl<T> RefFrom<&Cell<T>> for T
where
    T: Copy,
{
    #[inline(always)]
    fn ref_from(value: &Cell<T>) -> Self {
        value.get()
    }
}

impl<T> RefFrom<Cell<T>> for T {
    #[inline(always)]
    fn ref_from(value: Cell<T>) -> Self {
        value.into_inner()
    }
}

impl<'a, T> RefFrom<&'a mut Cell<T>> for &'a mut T {
    #[inline(always)]
    fn ref_from(value: &'a mut Cell<T>) -> Self {
        value.get_mut()
    }
}
