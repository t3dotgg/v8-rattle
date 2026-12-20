//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/rotate.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_::{__Cr___move_T_T_T_111_41e95, __Cr___move_T_T_T_111_fb40d};
use crate::lib::__algorithm::move_backward::{__Cr___move_backward_T_T_T_117_6f745, __Cr___move_backward_T_T_T_117_78beb};
use crate::lib::__algorithm::swap_ranges::{__Cr___swap_ranges_T_T_T_50_41027, __Cr___swap_ranges_T_T_T_50_5d655};
use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__utility::pair::{pair, pair_2cb7, pair_f8e8, pair_span_const_u8_f2cd};
use crate::src::maglev::maglev_ir::Node;

#[inline]
pub unsafe fn __Cr___rotate_left_T_T_37_2f3a3<T: Copy>(__first: *mut T, __last: *mut T) -> *mut T {
    let tmp = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<T>(__first);
    let lm1 = __Cr___move_T_T_T_111_41e95::<T>(
        _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_e1aa5::<T>(__first, 1),
        __last,
        __first,
    )
    .__out_;
    *lm1 = tmp;
    lm1
}

#[inline]
pub unsafe fn __Cr___rotate_left_T_T_37_743ff<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
) -> __wrap_iter<*mut T> {
    let tmp = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<T>(__first);
    let lm1 = __Cr___move_T_T_T_111_fb40d::<T>(
        _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_f965f::<T>(__first, 1),
        __last,
        __first,
    )
    .__out_;
    *lm1.op_deref() = tmp;
    lm1
}

#[inline]
pub unsafe fn __Cr___rotate_right_T_T_49_98c55<T: Copy>(__first: *mut T, __last: *mut T) -> *mut T {
    let lm1 = _IterOps__ClassicAlgPolicy::__Cr_prev_T_isize_156_0ec8b::<T>(__last, 1);
    let tmp = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<T>(lm1);
    let fp1 = __Cr___move_backward_T_T_T_117_78beb::<T>(__first, lm1, __last).__out_;
    *__first = tmp;
    fp1
}

#[inline]
pub unsafe fn __Cr___rotate_right_T_T_49_b64bb<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
) -> __wrap_iter<*mut T> {
    let lm1 = _IterOps__ClassicAlgPolicy::__Cr_prev_T_isize_156_a856b::<T>(__last, 1);
    let tmp = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<T>(lm1);
    let fp1 = __Cr___move_backward_T_T_T_117_6f745::<T>(__first, lm1, __last).__out_;
    *__first.op_deref() = tmp;
    fp1
}

#[inline]
pub unsafe fn __rotate_forward<T: Copy, U: Copy>(
    mut __first: __wrap_iter<*mut pair<T, U>>,
    mut __middle: __wrap_iter<*mut pair<T, U>>,
    __last: __wrap_iter<*mut pair<T, U>>,
) -> __wrap_iter<*mut pair<T, U>> {
    let mut i = __middle;
    loop {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_6094b::<T, U>(__first, i);
        __wrap_iter::<*mut pair<T, U>>::__Cr_op_inc_0be8d(&raw mut __first);
        let p_1 = __wrap_iter::<*mut pair<T, U>>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut pair<T, U>>;
        if __Cr_op_eq_T_T_bc68b::<pair<T, U>>(*p_1, __last) {
            break;
        }
        if __Cr_op_eq_T_T_bc68b::<pair<T, U>>(__first, __middle) {
            __middle = i;
        }
    }
    let r = __first;
    if !__Cr_op_eq_T_T_bc68b::<pair<T, U>>(__first, __middle) {
        i = __middle;
        loop {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_6094b::<T, U>(__first, i);
            __wrap_iter::<*mut pair<T, U>>::__Cr_op_inc_0be8d(&raw mut __first);
            let p_3 =
                __wrap_iter::<*mut pair<T, U>>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut pair<T, U>>;
            if __Cr_op_eq_T_T_bc68b::<pair<T, U>>(*p_3, __last) {
                if __Cr_op_eq_T_T_bc68b::<pair<T, U>>(__first, __middle) {
                    break;
                }
                i = __middle;
            } else if __Cr_op_eq_T_T_bc68b::<pair<T, U>>(__first, __middle) {
                __middle = i;
            }
        }
    }
    r
}

#[inline]
pub unsafe fn __rotate_forward_323a(
    mut __first: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    mut __middle: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    __last: __wrap_iter<*mut pair_span_const_u8_f2cd>,
) -> __wrap_iter<*mut pair_span_const_u8_f2cd> {
    let mut i = __middle;
    loop {
        _IterOps__ClassicAlgPolicy::iter_swap_c381(__first, i);
        __wrap_iter::<*mut pair_span_const_u8_f2cd>::__Cr_op_inc_0be8d(&raw mut __first);
        let p_1 = __wrap_iter::<*mut pair_span_const_u8_f2cd>::__Cr_op_inc_0be8d(&raw mut i)
            as *const __wrap_iter<*mut pair_span_const_u8_f2cd>;
        if __Cr_op_eq_T_T_bc68b::<pair_span_const_u8_f2cd>(*p_1, __last) {
            break;
        }
        if __Cr_op_eq_T_T_bc68b::<pair_span_const_u8_f2cd>(__first, __middle) {
            __middle = i;
        }
    }
    let r = __first;
    if !__Cr_op_eq_T_T_bc68b::<pair_span_const_u8_f2cd>(__first, __middle) {
        i = __middle;
        loop {
            _IterOps__ClassicAlgPolicy::iter_swap_c381(__first, i);
            __wrap_iter::<*mut pair_span_const_u8_f2cd>::__Cr_op_inc_0be8d(&raw mut __first);
            let p_3 = __wrap_iter::<*mut pair_span_const_u8_f2cd>::__Cr_op_inc_0be8d(&raw mut i)
                as *const __wrap_iter<*mut pair_span_const_u8_f2cd>;
            if __Cr_op_eq_T_T_bc68b::<pair_span_const_u8_f2cd>(*p_3, __last) {
                if __Cr_op_eq_T_T_bc68b::<pair_span_const_u8_f2cd>(__first, __middle) {
                    break;
                }
                i = __middle;
            } else if __Cr_op_eq_T_T_bc68b::<pair_span_const_u8_f2cd>(__first, __middle) {
                __middle = i;
            }
        }
    }
    r
}

#[inline]
pub unsafe fn __rotate_forward_1040(
    mut __first: *mut pair<i32, *mut Node>,
    mut __middle: *mut pair<i32, *mut Node>,
    __last: *mut pair<i32, *mut Node>,
) -> *mut pair<i32, *mut Node> {
    let mut i = __middle;
    loop {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_807f5::<i32, *mut Node>(__first, i);
        __first = __first.add(1);
        i = i.add(1);
        if i == __last {
            break;
        }
        if __first == __middle {
            __middle = i;
        }
    }
    let r = __first;
    if __first != __middle {
        i = __middle;
        loop {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_807f5::<i32, *mut Node>(__first, i);
            __first = __first.add(1);
            i = i.add(1);
            if i == __last {
                if __first == __middle {
                    break;
                }
                i = __middle;
            } else if __first == __middle {
                __middle = i;
            }
        }
    }
    r
}

#[inline]
pub unsafe fn __Cr___rotate_random_access_T_T_T_91_39adf<T: Copy>(
    mut __first: *mut T,
    __middle: *mut T,
    __sent: *mut T,
) -> *mut T {
    let mut left = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<T>(__first, __middle);
    let mut right = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<T>(__middle, __sent);
    let last = __first.offset(right);
    let mut min_len = left.min(right);
    while min_len > 0 {
        if left <= right {
            loop {
                __Cr___swap_ranges_T_T_T_50_5d655::<T>(__first, __first.offset(left), __first.offset(left));
                __first = __first.offset(left);
                right = right.wrapping_sub(left);
                if left > right {
                    break;
                }
            }
            min_len = right;
        } else {
            loop {
                __Cr___swap_ranges_T_T_T_50_5d655::<T>(
                    __first.offset(left.wrapping_sub(right)),
                    __first.offset(left),
                    __first.offset(left),
                );
                left = left.wrapping_sub(right);
                if left <= right {
                    break;
                }
            }
            min_len = left;
        }
    }
    last
}

#[inline]
pub unsafe fn __Cr___rotate_random_access_T_T_T_91_f47e5<T: Copy>(
    mut __first: __wrap_iter<*mut T>,
    __middle: __wrap_iter<*mut T>,
    __sent: __wrap_iter<*mut T>,
) -> __wrap_iter<*mut T> {
    let mut left = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<T>(__first, __middle);
    let mut right = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<T>(__middle, __sent);
    let last = __first.__Cr_op_add_isize_const_972f5(right);
    let mut min_len = left.min(right);
    while min_len > 0 {
        if left <= right {
            loop {
                __Cr___swap_ranges_T_T_T_50_41027::<T>(
                    __first,
                    __first.__Cr_op_add_isize_const_972f5(left),
                    __first.__Cr_op_add_isize_const_972f5(left),
                );
                __wrap_iter::<*mut T>::__Cr_op_add_assign_isize_e160d(&raw mut __first, left);
                right = right.wrapping_sub(left);
                if left > right {
                    break;
                }
            }
            min_len = right;
        } else {
            loop {
                __Cr___swap_ranges_T_T_T_50_41027::<T>(
                    __first.__Cr_op_add_isize_const_972f5(left.wrapping_sub(right)),
                    __first.__Cr_op_add_isize_const_972f5(left),
                    __first.__Cr_op_add_isize_const_972f5(left),
                );
                left = left.wrapping_sub(right);
                if left <= right {
                    break;
                }
            }
            min_len = left;
        }
    }
    last
}

#[inline]
pub unsafe fn __Cr___rotate_impl_T_T_T_random_access_iterator_tag_145_03125<T: Copy>(
    __first: *mut T,
    __middle: *mut T,
    __last: *mut T,
    p4: random_access_iterator_tag,
) -> *mut T {
    if _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_e1aa5::<T>(__first, 1) == __middle {
        return __Cr___rotate_left_T_T_37_2f3a3::<T>(__first, __last);
    }
    if _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_e1aa5::<T>(__middle, 1) == __last {
        return __Cr___rotate_right_T_T_49_98c55::<T>(__first, __last);
    }
    __Cr___rotate_random_access_T_T_T_91_39adf::<T>(__first, __middle, __last)
}

#[inline]
pub unsafe fn __Cr___rotate_impl_T_T_T_random_access_iterator_tag_145_1359f<T: Copy, U: Copy>(
    __first: __wrap_iter<*mut pair<T, U>>,
    __middle: __wrap_iter<*mut pair<T, U>>,
    __last: __wrap_iter<*mut pair<T, U>>,
    p4: random_access_iterator_tag,
) -> __wrap_iter<*mut pair<T, U>> {
    __rotate_forward::<T, U>(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate_impl_2ca9(
    __first: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    __middle: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    __last: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    p4: random_access_iterator_tag,
) -> __wrap_iter<*mut pair_span_const_u8_f2cd> {
    __rotate_forward_323a(__first, __middle, __last)
}

#[inline]
pub unsafe fn __Cr___rotate_impl_T_T_T_random_access_iterator_tag_145_e2d63<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __middle: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    p4: random_access_iterator_tag,
) -> __wrap_iter<*mut T> {
    if __Cr_op_eq_T_T_bc68b::<T>(_IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_f965f::<T>(__first, 1), __middle) {
        return __Cr___rotate_left_T_T_37_743ff::<T>(__first, __last);
    }
    if __Cr_op_eq_T_T_bc68b::<T>(_IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_f965f::<T>(__middle, 1), __last) {
        return __Cr___rotate_right_T_T_49_b64bb::<T>(__first, __last);
    }
    __Cr___rotate_random_access_T_T_T_91_f47e5::<T>(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate_impl_3239(
    __first: *mut pair<i32, *mut Node>,
    __middle: *mut pair<i32, *mut Node>,
    __last: *mut pair<i32, *mut Node>,
    p4: random_access_iterator_tag,
) -> *mut pair<i32, *mut Node> {
    __rotate_forward_1040(__first, __middle, __last)
}

#[inline]
pub unsafe fn __Cr___rotate_T_T_T_163_44db5<T: Copy>(
    __first: *mut T,
    __middle: *mut T,
    __last: *mut T,
) -> pair<*mut T, *mut T> {
    let last_iter = _IterOps__ClassicAlgPolicy::next::<*mut T>(__middle, __last);
    if __first == __middle {
        return pair::<*mut T, *mut T>::__Cr_new_T_T_155_a811d(last_iter, last_iter);
    }
    if __middle == __last {
        return pair::<*mut T, *mut T>::__Cr_new_T_T_155_a811d(__first, last_iter);
    }
    let result = __Cr___rotate_impl_T_T_T_random_access_iterator_tag_145_03125::<T>(
        __first,
        __middle,
        last_iter,
        rt::zeroed!(random_access_iterator_tag),
    );
    pair::<*mut T, *mut T>::__Cr_new_T_T_155_a811d(result, last_iter)
}

#[inline]
pub unsafe fn __Cr___rotate_T_T_T_163_aa3f1<T: Copy, U: Copy>(
    __first: __wrap_iter<*mut pair<T, U>>,
    __middle: __wrap_iter<*mut pair<T, U>>,
    __last: __wrap_iter<*mut pair<T, U>>,
) -> pair<__wrap_iter<*mut pair<T, U>>, __wrap_iter<*mut pair<T, U>>> {
    let last_iter = _IterOps__ClassicAlgPolicy::next::<__wrap_iter<*mut pair<T, U>>>(__middle, __last);
    if __Cr_op_eq_T_T_bc68b::<pair<T, U>>(__first, __middle) {
        return pair::<__wrap_iter<*mut pair<T, U>>, __wrap_iter<*mut pair<T, U>>>::__Cr_new_T_T_155_a811d(
            last_iter, last_iter,
        );
    }
    if __Cr_op_eq_T_T_bc68b::<pair<T, U>>(__middle, __last) {
        return pair::<__wrap_iter<*mut pair<T, U>>, __wrap_iter<*mut pair<T, U>>>::__Cr_new_T_T_155_a811d(
            __first, last_iter,
        );
    }
    let result = __Cr___rotate_impl_T_T_T_random_access_iterator_tag_145_1359f::<T, U>(
        __first,
        __middle,
        last_iter,
        rt::zeroed!(random_access_iterator_tag),
    );
    pair::<__wrap_iter<*mut pair<T, U>>, __wrap_iter<*mut pair<T, U>>>::__Cr_new_T_T_155_a811d(result, last_iter)
}

#[inline]
pub unsafe fn __rotate_bbe3(
    __first: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    __middle: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    __last: __wrap_iter<*mut pair_span_const_u8_f2cd>,
) -> pair_2cb7 {
    let last_iter = _IterOps__ClassicAlgPolicy::next::<__wrap_iter<*mut pair_span_const_u8_f2cd>>(__middle, __last);
    if __Cr_op_eq_T_T_bc68b::<pair_span_const_u8_f2cd>(__first, __middle) {
        return pair_2cb7::__Cr_new_T_T_155_a811d(last_iter, last_iter);
    }
    if __Cr_op_eq_T_T_bc68b::<pair_span_const_u8_f2cd>(__middle, __last) {
        return pair_2cb7::__Cr_new_T_T_155_a811d(__first, last_iter);
    }
    let result = __rotate_impl_2ca9(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair_2cb7::__Cr_new_T_T_155_a811d(result, last_iter)
}

#[inline]
pub unsafe fn __Cr___rotate_T_T_T_163_fd285<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __middle: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
) -> pair<__wrap_iter<*mut T>, __wrap_iter<*mut T>> {
    let last_iter = _IterOps__ClassicAlgPolicy::next::<__wrap_iter<*mut T>>(__middle, __last);
    if __Cr_op_eq_T_T_bc68b::<T>(__first, __middle) {
        return pair::<__wrap_iter<*mut T>, __wrap_iter<*mut T>>::__Cr_new_T_T_155_a811d(last_iter, last_iter);
    }
    if __Cr_op_eq_T_T_bc68b::<T>(__middle, __last) {
        return pair::<__wrap_iter<*mut T>, __wrap_iter<*mut T>>::__Cr_new_T_T_155_a811d(__first, last_iter);
    }
    let result = __Cr___rotate_impl_T_T_T_random_access_iterator_tag_145_e2d63::<T>(
        __first,
        __middle,
        last_iter,
        rt::zeroed!(random_access_iterator_tag),
    );
    pair::<__wrap_iter<*mut T>, __wrap_iter<*mut T>>::__Cr_new_T_T_155_a811d(result, last_iter)
}

#[inline]
pub unsafe fn __rotate_441d(
    __first: *mut pair<i32, *mut Node>,
    __middle: *mut pair<i32, *mut Node>,
    __last: *mut pair<i32, *mut Node>,
) -> pair_f8e8 {
    let last_iter = _IterOps__ClassicAlgPolicy::next::<*mut pair<i32, *mut Node>>(__middle, __last);
    if __first == __middle {
        return pair_f8e8::__Cr_new_T_T_155_a811d(last_iter, last_iter);
    }
    if __middle == __last {
        return pair_f8e8::__Cr_new_T_T_155_a811d(__first, last_iter);
    }
    let result = __rotate_impl_3239(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair_f8e8::__Cr_new_T_T_155_a811d(result, last_iter)
}

#[inline]
pub unsafe fn rotate<T: Copy>(__first: *mut T, __middle: *mut T, __last: *mut T) -> *mut T {
    __Cr___rotate_T_T_T_163_44db5::<T>(__first, __middle, __last).first
}
