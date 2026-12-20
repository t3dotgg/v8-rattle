// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/graph-assembler.cc, src/compiler/graph-assembler.h
// What libv8.so has in another form than src/compiler/graph_assembler.rs, or alone.

use super::*;
use crate::lib::functional::{Destroy_3_2, NewCopy_2_2, New_3_2};

impl<T: Copy, Cond: Copy> IfBuilder1<T, Cond> {
    #[inline]
    pub unsafe fn new(gasm: *mut JSGraphAssembler, cond: TNode<Cond>, negate_cond: bool) -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: New_3_2,
    {
        Self {
            gasm,
            cond,
            negate_cond,
            hint: BranchHint::None,
            then_body: function_2::<TNode<T>>::new(),
            else_body: function_2::<TNode<T>>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn then(this: *mut Self, body: *const function_2<TNode<T>>) -> *mut Self
    where
        function_2<TNode<T>>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: NewCopy_2_2,
    {
        function_2::<TNode<T>>::assign(&raw mut (*this).then_body, body);
        this
    }

    #[inline]
    pub unsafe fn else_(this: *mut Self, body: *const function_2<TNode<T>>) -> *mut Self
    where
        function_2<TNode<T>>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: NewCopy_2_2,
    {
        function_2::<TNode<T>>::assign(&raw mut (*this).else_body, body);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: Destroy_3_2,
    {
        function_2::<TNode<T>>::destroy(&raw mut (*this).else_body);
        function_2::<TNode<T>>::destroy(&raw mut (*this).then_body);
    }
}

impl<T: Copy, Cond: Copy> rt::Destroy for IfBuilder1<T, Cond>
where
    __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: Destroy_3_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut IfBuilder1<T, Cond>) { IfBuilder1::<T, Cond>::destroy(this) }
}

impl JSGraphAssembler {
    #[inline]
    pub unsafe fn select_if<T: Copy>(ret: *mut IfBuilder1<T, Boolean>, this: *mut Self, cond: TNode<Boolean>)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: New_3_2,
    {
        *ret = IfBuilder1::<T, Boolean>::new(this, cond, false);
    }

    #[inline]
    pub unsafe fn machine_select_if<T: Copy>(ret: *mut IfBuilder1<T, Word32T>, this: *mut Self, cond: TNode<Word32T>)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: New_3_2,
    {
        *ret = IfBuilder1::<T, Word32T>::new(this, cond, false);
    }
}
