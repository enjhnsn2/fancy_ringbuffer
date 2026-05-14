// Licensed under the Apache License, Version 2.0 or the MIT License.
// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright Tock Contributors 2022.
use core::ops::Range;

#[flux_rs::extern_spec]
#[flux_rs::refined_by(start: Idx, end: Idx)]
struct Range<Idx> {
    #[flux_rs::field(Idx[start])]
    start: Idx,
    #[flux_rs::field(Idx[end])]
    end: Idx,
}


/// A thin wrapper around `[T]` whose primary purpose is to give Flux a
/// single place to attach slice-level refinement specs.
#[flux_rs::opaque]
#[flux_rs::refined_by(len: int, get: int -> T)]
#[repr(transparent)]
pub struct FluxSlice<T>([T]);

impl<T> FluxSlice<T> {
    // The output map `f` is existential: callers learn the length is `n`,
    // but do not learn anything about the initial contents.
    #[flux_rs::trusted]
    #[flux_rs::sig(fn(&mut [T][@n]) -> &mut FluxSlice<T>{fs: fs.len == n})]
    pub fn from_mut(slice: &mut [T]) -> &mut FluxSlice<T> {
        // SAFETY: FluxSlice<T> is repr(transparent) over [T]
        unsafe { &mut *(slice as *mut [T] as *mut FluxSlice<T>) }
    }

    #[flux_rs::trusted]
    #[flux_rs::sig(fn(&FluxSlice<T>[@n, @f]) -> usize[n])]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    #[flux_rs::trusted]
    #[flux_rs::sig(fn(&FluxSlice<T>[@n, @f], Range<usize>[@lo, @hi]) -> &FluxSlice<T>[hi - lo, |i| f(lo + i)])]
    pub fn subslice(&self, range: Range<usize>) -> &FluxSlice<T> {
        let slice = &self.0[range];
        // SAFETY: FluxSlice<T> is repr(transparent) over [T]
        unsafe { &*(slice as *const [T] as *const FluxSlice<T>) }
    }

    // The left half gets f(0..mid) and the right half gets f(mid..n), re-indexed.
    #[flux_rs::trusted]
    #[flux_rs::sig(fn(&FluxSlice<T>[@n, @f], usize[@mid]) -> (&FluxSlice<T>[mid, |i| f(i)], &FluxSlice<T>[n - mid, |i| f(mid + i)]))]
    pub fn split_at(&self, mid: usize) -> (&FluxSlice<T>, &FluxSlice<T>) {
        let (left, right) = self.0.split_at(mid);
        // SAFETY: FluxSlice<T> is repr(transparent) over [T]
        unsafe {
            (
                &*(left as *const [T] as *const FluxSlice<T>),
                &*(right as *const [T] as *const FluxSlice<T>),
            )
        }
    }
}

#[flux_rs::trusted]
impl<T> core::ops::Index<usize> for FluxSlice<T> {
    type Output = T;
    fn index(&self, index: usize) -> &T {
        &self.0[index]
    }
}

#[flux_rs::trusted]
impl<T> core::ops::IndexMut<usize> for FluxSlice<T> {
    fn index_mut(&mut self, index: usize) -> &mut T {
        &mut self.0[index]
    }
}

#[flux_rs::trusted]
impl<T> core::ops::Index<core::ops::Range<usize>> for FluxSlice<T> {
    type Output = [T];
    fn index(&self, range: core::ops::Range<usize>) -> &[T] {
        &self.0[range]
    }
}
