//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move.h

use crate::lib::__algorithm::copy_move_common::{
    __Cr___copy_move_unwrap_iters_T_T_T_89_3cc43, __Cr___copy_move_unwrap_iters_T_T_T_89_77ca3,
    __Cr___copy_move_unwrap_iters_T_T_T_89_8ae7d, __Cr___copy_move_unwrap_iters_T_T_T_89_90d19,
    __Cr___copy_move_unwrap_iters_T_T_T_89_a2045, __Cr___copy_move_unwrap_iters_T_T_T_89_c25b3,
    __Cr___copy_move_unwrap_iters_T_T_T_89_d75e9, __Cr___copy_move_unwrap_iters_T_T_T_89_d9811,
    __Cr___copy_move_unwrap_iters_T_T_T_89_e15df, __Cr___copy_move_unwrap_iters_T_T_T_89_eb4bb,
    __Cr___copy_move_unwrap_iters_T_T_T_89_ed5ab, __Cr___copy_trivial_impl_T_T_T_58_37219,
    __Cr___copy_trivial_impl_T_T_T_58_85ca5, __Cr___copy_trivial_impl_T_T_T_58_c7911,
};
use crate::lib::__algorithm::in_out_result::{__in_out_result, __in_out_result_string_ptr_string_ptr};
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_178e3, reverse_iterator};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__utility::pair::pair;
use crate::lib::string::basic_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_impl__ClassicAlgPolicy {
    pub _empty: u8,
}

impl __move_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_44_e83f5<T: Copy, U: Copy>(
        self,
        mut __first: *mut pair<T, U>,
        __last: *mut pair<T, U>,
        mut __result: *mut pair<T, U>,
    ) -> __in_out_result<*mut pair<T, U>, *mut pair<T, U>> {
        while __first != __last {
            pair::<T, U>::__Cr_op_assign_T_a1b69(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<T, U>>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut pair<T, U>, *mut pair<T, U>> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_44_9d769<T: Copy>(
        self,
        mut __first: reverse_iterator<*mut T>,
        __last: reverse_iterator<*mut T>,
        mut __result: reverse_iterator<__wrap_iter<*mut T>>,
    ) -> __in_out_result<reverse_iterator<*mut T>, reverse_iterator<__wrap_iter<*mut T>>> {
        while __Cr_op_ne_T_T_222_178e3::<T>(__first, __last) {
            *__result.__Cr_op_deref_const_390b9() =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<T>(__first);
            reverse_iterator::<*mut T>::__Cr_op_inc_a5871(&raw mut __first);
            reverse_iterator::<__wrap_iter<*mut T>>::__Cr_op_inc_993af(&raw mut __result);
        }
        __in_out_result::<reverse_iterator<*mut T>, reverse_iterator<__wrap_iter<*mut T>>> {
            __in_: __first,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_44_d13d5<T: Copy, U: Copy>(
        self,
        mut __first: reverse_iterator<*mut pair<T, U>>,
        __last: reverse_iterator<*mut pair<T, U>>,
        mut __result: reverse_iterator<__wrap_iter<*mut pair<T, U>>>,
    ) -> __in_out_result<reverse_iterator<*mut pair<T, U>>, reverse_iterator<__wrap_iter<*mut pair<T, U>>>> {
        while __Cr_op_ne_T_T_222_178e3::<pair<T, U>>(__first, __last) {
            pair::<T, U>::__Cr_op_assign_T_a1b69(
                __result.__Cr_op_deref_const_390b9(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<pair<T, U>>(__first),
            );
            reverse_iterator::<*mut pair<T, U>>::__Cr_op_inc_a5871(&raw mut __first);
            reverse_iterator::<__wrap_iter<*mut pair<T, U>>>::__Cr_op_inc_993af(&raw mut __result);
        }
        __in_out_result::<reverse_iterator<*mut pair<T, U>>, reverse_iterator<__wrap_iter<*mut pair<T, U>>>> {
            __in_: __first,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_44_7b441<T: Copy>(
        self,
        mut __first: reverse_iterator<*mut T>,
        __last: reverse_iterator<*mut T>,
        mut __result: reverse_iterator<*mut T>,
    ) -> __in_out_result<reverse_iterator<*mut T>, reverse_iterator<*mut T>> {
        while __Cr_op_ne_T_T_222_178e3::<T>(__first, __last) {
            *__result.__Cr_op_deref_const_71233() =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<T>(__first);
            reverse_iterator::<*mut T>::__Cr_op_inc_a5871(&raw mut __first);
            reverse_iterator::<*mut T>::__Cr_op_inc_a5871(&raw mut __result);
        }
        __in_out_result::<reverse_iterator<*mut T>, reverse_iterator<*mut T>> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_string_ptr(
        self,
        mut __first: *mut basic_string<i8>,
        __last: *mut basic_string<i8>,
        mut __result: *mut basic_string<i8>,
    ) -> __in_out_result_string_ptr_string_ptr {
        while __first != __last {
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_string_ptr_string_ptr { __in_: __first, __out_: __result }
    }

    /// At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_104_c9459<_In: Copy>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __Cr___copy_trivial_impl_T_T_T_58_85ca5::<_In>(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_104_2b517<_In: Copy>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __Cr___copy_trivial_impl_T_T_T_58_37219::<_In>(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_T_const_104_806af<_In: Copy, const N: usize>(
        self,
        __first: *mut _In,
        __last: *mut _In,
        __result: *mut _In,
    ) -> __in_out_result<*mut _In, *mut _In> {
        __Cr___copy_trivial_impl_T_T_T_58_c7911::<_In, N>(__first, __last, __result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_impl_call_Lambda<_InIter> {
    pub __result: *mut _InIter,
}

#[inline]
pub unsafe fn __Cr___move_T_T_T_111_41e95<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_77ca3::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___move_T_T_T_111_20087<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_d9811::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___move_T_T_T_111_fab71<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_a2045::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___move_T_T_T_111_2da97<T: Copy, const N: usize>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> __in_out_result<*mut T, *mut T> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_d75e9::<T, N>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___move_T_T_T_111_fb40d<T: Copy>(
    __first: __wrap_iter<*mut T>,
    __last: __wrap_iter<*mut T>,
    __result: __wrap_iter<*mut T>,
) -> __in_out_result<__wrap_iter<*mut T>, __wrap_iter<*mut T>> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_3cc43::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___move_T_T_T_111_8070b<T: Copy, U: Copy>(
    __first: *mut pair<T, U>,
    __last: *mut pair<T, U>,
    __result: *mut pair<T, U>,
) -> __in_out_result<*mut pair<T, U>, *mut pair<T, U>> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_c25b3::<T, U>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___move_T_T_T_111_576a1<T: Copy, U: Copy>(
    __first: *mut pair<T, U>,
    __last: *mut pair<T, U>,
    __result: __wrap_iter<*mut pair<T, U>>,
) -> __in_out_result<*mut pair<T, U>, __wrap_iter<*mut pair<T, U>>> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_8ae7d::<T, U>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___move_T_T_T_111_3bad7<T: Copy, U: Copy>(
    __first: reverse_iterator<*mut pair<T, U>>,
    __last: reverse_iterator<*mut pair<T, U>>,
    __result: reverse_iterator<__wrap_iter<*mut pair<T, U>>>,
) -> __in_out_result<reverse_iterator<*mut pair<T, U>>, reverse_iterator<__wrap_iter<*mut pair<T, U>>>> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_90d19::<T, U>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___move_T_T_T_111_ec8a3<T: Copy>(
    __first: reverse_iterator<*mut T>,
    __last: reverse_iterator<*mut T>,
    __result: reverse_iterator<__wrap_iter<*mut T>>,
) -> __in_out_result<reverse_iterator<*mut T>, reverse_iterator<__wrap_iter<*mut T>>> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_e15df::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___move_T_T_T_111_2db7d<T: Copy>(
    __first: reverse_iterator<*mut T>,
    __last: reverse_iterator<*mut T>,
    __result: reverse_iterator<*mut T>,
) -> __in_out_result<reverse_iterator<*mut T>, reverse_iterator<*mut T>> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_ed5ab::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr___move_T_T_T_111_c0a51<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __result: __wrap_iter<*mut T>,
) -> __in_out_result<*mut T, __wrap_iter<*mut T>> {
    __Cr___copy_move_unwrap_iters_T_T_T_89_eb4bb::<T>(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr_move__T_T_T_118_aa873<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __Cr___move_T_T_T_111_41e95::<T>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_move__T_T_T_118_f980f<T: Copy>(__first: *mut T, __last: *mut T, __result: *mut T) -> *mut T {
    __Cr___move_T_T_T_111_fab71::<T>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_move__T_T_T_118_e2d17<T: Copy, const N: usize>(
    __first: *mut T,
    __last: *mut T,
    __result: *mut T,
) -> *mut T {
    __Cr___move_T_T_T_111_2da97::<T, N>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_move__T_T_T_118_c728d<T: Copy, U: Copy>(
    __first: *mut pair<T, U>,
    __last: *mut pair<T, U>,
    __result: *mut pair<T, U>,
) -> *mut pair<T, U> {
    __Cr___move_T_T_T_111_8070b::<T, U>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_move__T_T_T_118_fe517(__first: *mut u8, __last: *mut u8, __result: *mut u8) -> *mut u8 {
    __Cr___move_T_T_T_111_20087::<u8>(__first, __last, __result).__out_
}
