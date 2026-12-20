// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/deque
// What libv8.so has in another form than src/copies/lib/deque.rs, or alone.

use super::*;

impl deque::deque<PairDefaultForegroundTaskRunnerNestability> {
    pub unsafe fn erase(
        this: *mut Self,
        __f: __deque_iterator<
            PairDefaultForegroundTaskRunnerNestability,
            *const PairDefaultForegroundTaskRunnerNestability,
            *const *const PairDefaultForegroundTaskRunnerNestability,
        >,
    ) -> __deque_iterator<
        PairDefaultForegroundTaskRunnerNestability,
        *mut PairDefaultForegroundTaskRunnerNestability,
        *mut *mut PairDefaultForegroundTaskRunnerNestability,
    > {
        rt::check!(!eq_2(__f, __deque_iterator::new(Self::end_mut::<32>(this))), __libcpp_verbose_abort(c"%s".as_ptr(), c"deque:2334: libc++ Hardening assertion __f != end() failed: deque::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let b = Self::begin_mut::<32>(this);
        let pos = sub_2::<_, 32>(__f, __deque_iterator::new(b));
        let p = b.add::<32>(pos);
        let a = Self::__alloc(this);
        if pos as usize <= Self::size(this).wrapping_sub(1) / 2 {
            // erase from front
            move_backward_deque_iterator(b, p, next(p, 1));
            allocator_traits::<allocator<PairDefaultForegroundTaskRunnerNestability>>::destroy::<_, (), 0>(
                *a,
                b.deref(),
            );
            let p_2 = Self::__size_mut(this);
            *p_2 = (*p_2).wrapping_sub(1);
            (*this).__start = (*this).__start.wrapping_add(1);
            Self::__maybe_remove_front_spare::<32>(this, true);
        } else {
            // erase from back
            let i = move_deque_iterator(next(p, 1), Self::end_mut::<32>(this), p);
            allocator_traits::<allocator<PairDefaultForegroundTaskRunnerNestability>>::destroy::<_, (), 0>(
                *a,
                i.deref(),
            );
            let p_2 = Self::__size_mut(this);
            *p_2 = (*p_2).wrapping_sub(1);
            Self::__maybe_remove_back_spare::<32>(this, true);
        }
        Self::begin_mut::<32>(this).add::<32>(pos)
    }
}

impl deque::deque<__state> {
    pub unsafe fn pop_back_i8(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        let p = Self::size(this).wrapping_add((*this).__start).wrapping_sub(1);
        allocator_traits::<allocator<__state>>::destroy(
            *a,
            (*__split_buffer_pointer_layout::begin_mut(&raw mut (*this).__map.base).add(p / 5)).add(p % 5),
        );
        let p_2 = Self::__size_mut(this);
        *p_2 = (*p_2).wrapping_sub(1);
        Self::__maybe_remove_back_spare::<5>(this, true);
    }
}
