//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iterator_operations.h

use crate::experimental::redline::copies::lib::__algorithm::iter_swap::iter_swap_8699;
use crate::experimental::redline::core_::builder::Variable;
use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::lib::__iterator::wrap_iter::__wrap_iter;

impl _IterOps__ClassicAlgPolicy {
    /// iter_swap
    #[inline]
    pub unsafe fn iter_swap_290b(__a: __wrap_iter<*mut Variable>, __b: __wrap_iter<*mut Variable>) {
        iter_swap_8699(__a, __b);
    }

    /// advance with sentinel, a la std::ranges::advance
    #[inline]
    pub unsafe fn __advance_to___wrap_iter_u32_ptr(
        __iter: *mut __wrap_iter<*mut u32>,
        __count: isize,
        __sentinel: __wrap_iter<*mut u32>,
    ) -> isize {
        Self::__advance_to___wrap_iter_u32_ptr_random_access_iterator_tag(
            __iter,
            __count,
            __sentinel,
            rt::zeroed!(random_access_iterator_tag),
        )
    }

    /// advance with sentinel, a la std::ranges::advance -- RandomIterator specialization
    #[inline]
    pub unsafe fn __advance_to___wrap_iter_u32_ptr_random_access_iterator_tag(
        __iter: *mut __wrap_iter<*mut u32>,
        __count: isize,
        __sentinel: __wrap_iter<*mut u32>,
        p4: random_access_iterator_tag,
    ) -> isize {
        let mut dist = Self::__Cr_distance_T_T_92_d3af5::<u32>(*__iter, __sentinel);
        rt::check!(__count == 0 || (dist < 0) == (__count < 0), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"iterator_operations.h:209: libc++ Hardening assertion __count == 0 || (__dist < 0) == (__count < 0) failed: __sentinel must precede __iter when __count < 0\n".as_ptr()));
        if __count < 0 {
            dist = if dist > __count { dist } else { __count };
        } else {
            dist = if dist < __count { dist } else { __count };
        }
        __wrap_iter::<*mut u32>::__Cr_op_add_assign_isize_e160d(__iter, dist);
        __count.wrapping_sub(dist)
    }
}
