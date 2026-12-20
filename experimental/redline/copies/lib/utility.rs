//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::experimental::redline::core_::builder::BindingInfo;
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::selection::SelectorRegistryEntry;
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::experimental::redline::mutators::probing::Hit;
use crate::lib::map::MapUsizeString;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{
    TreeIteratorSelectorRegistryEntry, TreeIteratorSelectorRegistryEntry_2, TreeIteratorSelectorRegistryEntry_3,
};
use crate::lib::tuple::{get_mut_tuple_ref_2, get_mut_tuple_ref_3, tuple_0, tuple_1, tuple_1_2};
use crate::lib::utility::{
    PairStringBasicStringHit, PairStringTreeIterator, PairStringValueTypeHit, PairStringValueTypeStringBasicString,
    PairStringValueTypeStringMapUsize, PairStringViewValueType, PairUsizeValueTypeSignatureInfo,
    PairUsizeValueTypeUsizeVector, __integer_sequence_0, __priority_tag_0, __priority_tag_1, pair,
    piecewise_construct_t,
};
use crate::lib::vector::vector;

impl pair<string, MapUsizeString> {
    #[inline]
    pub unsafe fn destroy_string_map(this: *mut Self) {
        MapUsizeString::destroy_3(&raw mut (*this).second);
        string::destroy(&raw mut (*this).first);
    }
}

impl PairStringBasicStringHit {
    #[inline]
    pub unsafe fn destroy_hit(this: *mut Self) {
        vector::<Hit, allocator<Hit>>::destroy_2(&raw mut (*this).second);
        string::destroy(&raw mut (*this).first);
    }
}

impl pair<string, string> {
    #[inline]
    pub unsafe fn with_u1_i8_array_string(__u1: *const [i8; 7], __u2: *const string) -> Self {
        Self { first: string::with_s(__u1 as *const i8, rt::zeroed!(allocator<i8>)), second: string::new_copy(__u2) }
    }

    #[inline]
    pub unsafe fn with_u1_i8_array_string_ref(__u1: *const [i8; 9], __u2: *mut string) -> Self {
        Self { first: string::with_s(__u1 as *const i8, rt::zeroed!(allocator<i8>)), second: string::new_copy(__u2) }
    }

    #[inline]
    pub unsafe fn with_u1_string_string(__u1: *const string, __u2: *mut string) -> Self {
        Self { first: string::new_copy(__u1), second: string::new_copy(__u2) }
    }
}

impl pair<u32, u8> {
    #[inline]
    pub unsafe fn with_u1_i32_u32(__u1: i32, __u2: i32) -> Self { Self { first: __u1 as u32, second: __u2 as u8 } }
}

impl pair<string_view, BindingInfo> {
    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_binding_info(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut string_view>,
        __second_args: *mut tuple_1_2<*mut BindingInfo>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self {
        Self {
            first: *get_mut_tuple_ref_3::<string_view>(__first_args),
            second: BindingInfo::new_move(get_mut_tuple_ref_3::<BindingInfo>(__second_args)),
        }
    }
}

pub unsafe fn __try_key_extraction_impl(
    p1: __priority_tag_0,
    p2: impl Fn(*const string, *mut string_view) -> PairStringTreeIterator + Copy,
    __without_key: impl Fn(*mut string_view) -> PairStringTreeIterator + Copy,
    __args: *mut string_view,
) -> PairStringTreeIterator {
    __without_key(__args)
}

pub unsafe fn __try_key_extraction_impl_u32(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u32, *mut u32) + Copy,
    p3: impl Fn(u32) + Copy,
    __arg: *mut u32,
) {
    __with_key(__arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *mut string,
        *mut SelectorRegistryEntry<Program>,
    ) -> pair<TreeIteratorSelectorRegistryEntry, bool>
    + Copy,
    p3: impl Fn(*mut string, *mut SelectorRegistryEntry<Program>) -> pair<TreeIteratorSelectorRegistryEntry, bool> + Copy,
    __arg1: *mut string,
    __arg2: *mut SelectorRegistryEntry<Program>,
) -> pair<TreeIteratorSelectorRegistryEntry, bool> {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_string_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *mut string,
        *mut SelectorRegistryEntry<Generator>,
    ) -> pair<TreeIteratorSelectorRegistryEntry_2, bool>
    + Copy,
    p3: impl Fn(*mut string, *mut SelectorRegistryEntry<Generator>) -> pair<TreeIteratorSelectorRegistryEntry_2, bool>
    + Copy,
    __arg1: *mut string,
    __arg2: *mut SelectorRegistryEntry<Generator>,
) -> pair<TreeIteratorSelectorRegistryEntry_2, bool> {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_string_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *mut string,
        *mut SelectorRegistryEntry<Mutator>,
    ) -> pair<TreeIteratorSelectorRegistryEntry_3, bool>
    + Copy,
    p3: impl Fn(*mut string, *mut SelectorRegistryEntry<Mutator>) -> pair<TreeIteratorSelectorRegistryEntry_3, bool> + Copy,
    __arg1: *mut string,
    __arg2: *mut SelectorRegistryEntry<Mutator>,
) -> pair<TreeIteratorSelectorRegistryEntry_3, bool> {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string_tuple(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeStringMapUsize
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeStringMapUsize
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const string>,
    __tuple2: *mut tuple_0,
) -> PairStringValueTypeStringMapUsize {
    __with_key(get_mut_tuple_ref_2::<string>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeStringBasicString
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeStringBasicString
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut string>,
    __tuple2: *mut tuple_0,
) -> PairStringValueTypeStringBasicString {
    __with_key(get_mut_tuple_ref_3::<string>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string_tuple_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeHit
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeHit + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const string>,
    __tuple2: *mut tuple_0,
) -> PairStringValueTypeHit {
    __with_key(get_mut_tuple_ref_2::<string>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string_view(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string_view,
        piecewise_construct_t,
        *mut tuple_1<*const string_view>,
        tuple_0,
    ) -> PairStringViewValueType
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1<*const string_view>, tuple_0) -> PairStringViewValueType + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1<*const string_view>,
    __tuple2: tuple_0,
) -> PairStringViewValueType {
    __with_key(get_mut_tuple_ref_2::<string_view>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_usize_tuple(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const usize,
        *const piecewise_construct_t,
        *mut tuple_1<*const usize>,
        *mut tuple_0,
    ) -> PairUsizeValueTypeSignatureInfo
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const usize>, *mut tuple_0) -> PairUsizeValueTypeSignatureInfo
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const usize>,
    __tuple2: *mut tuple_0,
) -> PairUsizeValueTypeSignatureInfo {
    __with_key(get_mut_tuple_ref_2::<usize>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_usize_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const usize,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut usize>,
        *mut tuple_0,
    ) -> PairUsizeValueTypeUsizeVector
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut usize>, *mut tuple_0) -> PairUsizeValueTypeUsizeVector
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut usize>,
    __tuple2: *mut tuple_0,
) -> PairUsizeValueTypeUsizeVector {
    __with_key(get_mut_tuple_ref_3::<usize>(__tuple1), __pc, __tuple1, __tuple2)
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_string_tuple_2(
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeHit
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeHit
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeHit {
    __try_key_extraction_impl_piecewise_construct_t_string_tuple_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_string_tuple(
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeStringMapUsize
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeStringMapUsize
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeStringMapUsize {
    __try_key_extraction_impl_piecewise_construct_t_string_tuple(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_string_move(
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeStringBasicString
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeStringBasicString
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeStringBasicString {
    __try_key_extraction_impl_piecewise_construct_t_string_move(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_selector_registry_entry(
    __with_key: impl Fn(
        *const string,
        *mut string,
        *mut SelectorRegistryEntry<Program>,
    ) -> pair<TreeIteratorSelectorRegistryEntry, bool>
    + Copy,
    __without_key: impl Fn(
        *mut string,
        *mut SelectorRegistryEntry<Program>,
    ) -> pair<TreeIteratorSelectorRegistryEntry, bool>
    + Copy,
    __args: *mut string,
    __args_2: *mut SelectorRegistryEntry<Program>,
) -> pair<TreeIteratorSelectorRegistryEntry, bool> {
    __try_key_extraction_impl_string(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2)
}

pub unsafe fn __try_key_extraction_selector_registry_entry_2(
    __with_key: impl Fn(
        *const string,
        *mut string,
        *mut SelectorRegistryEntry<Generator>,
    ) -> pair<TreeIteratorSelectorRegistryEntry_2, bool>
    + Copy,
    __without_key: impl Fn(
        *mut string,
        *mut SelectorRegistryEntry<Generator>,
    ) -> pair<TreeIteratorSelectorRegistryEntry_2, bool>
    + Copy,
    __args: *mut string,
    __args_2: *mut SelectorRegistryEntry<Generator>,
) -> pair<TreeIteratorSelectorRegistryEntry_2, bool> {
    __try_key_extraction_impl_string_2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2)
}

pub unsafe fn __try_key_extraction_selector_registry_entry_3(
    __with_key: impl Fn(
        *const string,
        *mut string,
        *mut SelectorRegistryEntry<Mutator>,
    ) -> pair<TreeIteratorSelectorRegistryEntry_3, bool>
    + Copy,
    __without_key: impl Fn(
        *mut string,
        *mut SelectorRegistryEntry<Mutator>,
    ) -> pair<TreeIteratorSelectorRegistryEntry_3, bool>
    + Copy,
    __args: *mut string,
    __args_2: *mut SelectorRegistryEntry<Mutator>,
) -> pair<TreeIteratorSelectorRegistryEntry_3, bool> {
    __try_key_extraction_impl_string_3(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2)
}

pub unsafe fn __try_key_extraction_closure_string(
    __with_key: impl Fn(*const string, *mut string_view) -> PairStringTreeIterator + Copy,
    __without_key: impl Fn(*mut string_view) -> PairStringTreeIterator + Copy,
    __args: *mut string_view,
) -> PairStringTreeIterator {
    __try_key_extraction_impl(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_view(
    __with_key: impl Fn(
        *const string_view,
        piecewise_construct_t,
        *mut tuple_1<*const string_view>,
        tuple_0,
    ) -> PairStringViewValueType
    + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1<*const string_view>, tuple_0) -> PairStringViewValueType + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1<*const string_view>,
    __args_3: tuple_0,
) -> PairStringViewValueType {
    __try_key_extraction_impl_piecewise_construct_t_string_view(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_closure_u32(
    __with_key: impl Fn(*const u32, *mut u32) + Copy,
    __without_key: impl Fn(u32) + Copy,
    __args: *mut u32,
) {
    __try_key_extraction_impl_u32(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_usize_tuple(
    __with_key: impl Fn(
        *const usize,
        *const piecewise_construct_t,
        *mut tuple_1<*const usize>,
        *mut tuple_0,
    ) -> PairUsizeValueTypeSignatureInfo
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const usize>,
        *mut tuple_0,
    ) -> PairUsizeValueTypeSignatureInfo
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const usize>,
    __args_3: *mut tuple_0,
) -> PairUsizeValueTypeSignatureInfo {
    __try_key_extraction_impl_piecewise_construct_t_usize_tuple(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_usize_move(
    __with_key: impl Fn(
        *const usize,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut usize>,
        *mut tuple_0,
    ) -> PairUsizeValueTypeUsizeVector
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut usize>,
        *mut tuple_0,
    ) -> PairUsizeValueTypeUsizeVector
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut usize>,
    __args_3: *mut tuple_0,
) -> PairUsizeValueTypeUsizeVector {
    __try_key_extraction_impl_piecewise_construct_t_usize_move(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}
