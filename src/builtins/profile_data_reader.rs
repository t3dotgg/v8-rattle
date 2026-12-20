// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/profile-data-reader.cc, src/builtins/profile-data-reader.h

use crate::imports::{__errno_location, strtol, strtoul};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_const_iterator_b3e7};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair, pair_const_pair_usize_usize_bool};
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::{getline_i8_char_traits_i8_allocator_i8, getline_i8_char_traits_i8_allocator_i8_i8, istream};
use crate::lib::map::{__Cr_op_ne_T_T_02a41, __map_const_iterator, map_pair_usize_usize_bool};
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_7a4cb, __Cr_op_eq_T_T_95895, __hash_map_const_iterator, __hash_map_iterator,
    unordered_map_usize_usize,
};
use crate::opaque::__value_type_pair_usize_usize_bool;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::common::globals::{BranchHint, branch_hint};
use crate::src::copies::base::logging::CmpLTImpl_usize_i32;
use crate::src::copies::lib::sstream::istringstream;
use crate::src::flags::flags::v8_flags;
#[cfg(feature = "builtins")]
use crate::lib::__hash_table::{__hash_const_iterator_eeb8, __hash_iterator_97db};
#[cfg(feature = "builtins")]
use crate::lib::__utility::pair::pair_const_string_757d;
#[cfg(feature = "builtins")]
use crate::lib::unordered_map::unordered_map_string_41e4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileDataFromFileInternal {
    pub base: ProfileDataFromFile,
    pub hash_has_value_: bool,
}

impl ProfileDataFromFileInternal {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ProfileDataFromFile::ctor(this as *mut ProfileDataFromFile);
        (*this).hash_has_value_ = false;
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ProfileDataFromFile::dtor(this as *mut ProfileDataFromFile); }

    #[inline]
    pub unsafe fn hash_has_value(this: *const Self) -> bool { (*this).hash_has_value_ }

    #[inline]
    pub unsafe fn set_hash(this: *mut Self, hash: i32) {
        (*this).base.hash_ = hash;
        (*this).hash_has_value_ = true;
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn AddHintToBlock(this: *mut Self, true_block_id: usize, false_block_id: usize, hint: usize) {
        let _cmp = CmpLTImpl_usize_i32(hint, 2);
        rt::check!(_cmp, V8_Fatal, c"hint < 2");
        map_pair_usize_usize_bool::insert_pair_pair_usize_usize_bool_0(
            &raw mut (*this).base.block_hints_by_id,
            &mut __Cr_make_pair_T_T_525_9be21::<pair<usize, usize>, bool>(
                __Cr_make_pair_T_T_525_9be21::<usize, usize>(true_block_id, false_block_id),
                hint != 0,
            ),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn AddBlockExecutionCount(this: *mut Self, mut block_id: usize, mut executed_count: usize) {
        unordered_map_usize_usize::emplace_usize_ref::<*mut usize>(
            &raw mut (*this).base.executed_count_,
            &raw mut block_id,
            &raw mut executed_count,
        );
    }
}

#[cfg(feature = "builtins")]
pub unsafe fn EnsureInitProfileData() -> *const unordered_map_string_41e4 {
    if EnsureInitProfileData_data_guard.begin() {
        LeakyObject::<unordered_map_string_41e4, 40>::base_ctor_233_999d1(EnsureInitProfileData_data.p());
        EnsureInitProfileData_data_guard.end();
    }
    if *EnsureInitProfileData_initialized.p() {
        return LeakyObject::<unordered_map_string_41e4, 40>::base_get_79fc9(EnsureInitProfileData_data.p());
    }
    *EnsureInitProfileData_initialized.p() = true;
    let filename = (*v8_flags.p()).turbo_profiling_input.to_i8_ptr();
    if filename.is_null() {
        return LeakyObject::<unordered_map_string_41e4, 40>::base_get_79fc9(EnsureInitProfileData_data.p());
    }
    rt::local!(file, ifstream);
    ifstream::ctor(file, filename, ios_base::in_);
    let _file = rt::guard(file);
    rt::check!(ios::good(rt::virtual_base_const::<ifstream, ios>(file, -3)), V8_Fatal, c"Can't read log file");
    {
        rt::local!(line, basic_string<i8>);
        <basic_string<i8>>::ctor(line);
        let _line = rt::guard(line);
        while ios::to_bool(rt::virtual_base_const::<istream, ios>(
            getline_i8_char_traits_i8_allocator_i8(file as *mut istream, line),
            -3,
        )) {
            rt::local!(token, basic_string<i8>);
            <basic_string<i8>>::ctor(token);
            let _token = rt::guard(token);
            rt::local!(line_stream, istringstream);
            istringstream::__Cr_ctor_string_ref_u32_1dc80(line_stream, line, ios_base::in_);
            let _line_stream = rt::guard(line_stream);
            if ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                getline_i8_char_traits_i8_allocator_i8_i8(line_stream as *mut istream, token, b',' as i8),
                -3,
            )) {
                continue;
            }
            if op_eq_i8_char_traits_i8_allocator_i8(token, kBlockHintMarker.p() as *const i8) {
                // Any line starting with kBlockHintMarker is a basic block branch hint.
                // The format is:
                //   literal kBlockHintMarker , builtin_name , true_id , false_id , hint
                rt::local!(builtin_name, basic_string<i8>);
                <basic_string<i8>>::ctor(builtin_name);
                let _builtin_name = rt::guard(builtin_name);
                rt::check!(
                    !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                        getline_i8_char_traits_i8_allocator_i8_i8(
                            line_stream as *mut istream,
                            builtin_name,
                            b',' as i8
                        ),
                        -3
                    )),
                    V8_Fatal,
                    c"std::getline(line_stream, builtin_name, ',')"
                );
                rt::check!(
                    !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                        getline_i8_char_traits_i8_allocator_i8_i8(line_stream as *mut istream, token, b',' as i8),
                        -3
                    )),
                    V8_Fatal,
                    c"std::getline(line_stream, token, ',')"
                );
                let mut end: *mut i8 = std::ptr::null_mut::<i8>();
                *__errno_location() = 0;
                let true_id = strtoul(<basic_string<i8>>::__Cr_c_str_const_e0295(token), &raw mut end, 0) as u32;
                rt::check!(
                    *__errno_location() == 0 && end as *const i8 != <basic_string<i8>>::__Cr_c_str_const_e0295(token),
                    V8_Fatal,
                    c"errno == 0 && end != token.c_str()"
                );
                rt::check!(
                    !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                        getline_i8_char_traits_i8_allocator_i8_i8(line_stream as *mut istream, token, b',' as i8),
                        -3
                    )),
                    V8_Fatal,
                    c"std::getline(line_stream, token, ',')"
                );
                let false_id = strtoul(<basic_string<i8>>::__Cr_c_str_const_e0295(token), &raw mut end, 0) as u32;
                rt::check!(
                    *__errno_location() == 0 && end as *const i8 != <basic_string<i8>>::__Cr_c_str_const_e0295(token),
                    V8_Fatal,
                    c"errno == 0 && end != token.c_str()"
                );
                getline_i8_char_traits_i8_allocator_i8_i8(line_stream as *mut istream, token, b',' as i8);
                rt::check!(
                    ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)),
                    V8_Fatal,
                    c"line_stream.eof()"
                );
                let hint = strtoul(<basic_string<i8>>::__Cr_c_str_const_e0295(token), &raw mut end, 10);
                rt::check!(
                    *__errno_location() == 0 && end as *const i8 != <basic_string<i8>>::__Cr_c_str_const_e0295(token),
                    V8_Fatal,
                    c"errno == 0 && end != token.c_str()"
                );
                let hints_and_hash = unordered_map_string_41e4::__Cr_op_index_string_ref_d34e2(
                    LeakyObject::<unordered_map_string_41e4, 40>::base_get_79fc9(EnsureInitProfileData_data.p()),
                    builtin_name,
                );
                // Only the first hint for each branch will be used.
                ProfileDataFromFileInternal::AddHintToBlock(hints_and_hash, true_id as usize, false_id as usize, hint);
                rt::check!(
                    ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)),
                    V8_Fatal,
                    c"line_stream.eof()"
                );
            } else if op_eq_i8_char_traits_i8_allocator_i8(token, kBlockCounterMarker.p() as *const i8) {
                // Any line starting with kBlockCounterMarker is a basic block execution
                // count. The format is:
                //   literal kBlockCounterMarker , builtin_name , block_id , count
                rt::local!(builtin_name, basic_string<i8>);
                <basic_string<i8>>::ctor(builtin_name);
                let _builtin_name_2 = rt::guard(builtin_name);
                rt::check!(
                    !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                        getline_i8_char_traits_i8_allocator_i8_i8(
                            line_stream as *mut istream,
                            builtin_name,
                            b',' as i8
                        ),
                        -3
                    )),
                    V8_Fatal,
                    c"std::getline(line_stream, builtin_name, ',')"
                );
                rt::local!(block_id_str, basic_string<i8>);
                <basic_string<i8>>::ctor(block_id_str);
                let _block_id_str = rt::guard(block_id_str);
                rt::check!(
                    !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                        getline_i8_char_traits_i8_allocator_i8_i8(
                            line_stream as *mut istream,
                            block_id_str,
                            b',' as i8
                        ),
                        -3
                    )),
                    V8_Fatal,
                    c"std::getline(line_stream, block_id_str, ',')"
                );
                let mut end: *mut i8 = std::ptr::null_mut::<i8>();
                *__errno_location() = 0;
                let block_id =
                    strtoul(<basic_string<i8>>::__Cr_c_str_const_e0295(block_id_str), &raw mut end, 10) as u32;
                let _cmp = base_CmpEQImpl_T_T_424_52daf(*__errno_location(), 0);
                rt::check!(_cmp, V8_Fatal, c"(*__errno_location ()) == 0");
                rt::local!(executed_count_str, basic_string<i8>);
                <basic_string<i8>>::ctor(executed_count_str);
                let _executed_count_str = rt::guard(executed_count_str);
                rt::check!(
                    !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                        getline_i8_char_traits_i8_allocator_i8_i8(
                            line_stream as *mut istream,
                            executed_count_str,
                            b',' as i8
                        ),
                        -3
                    )),
                    V8_Fatal,
                    c"std::getline(line_stream, executed_count_str, ',')"
                );
                let executed_count =
                    strtoul(<basic_string<i8>>::__Cr_c_str_const_e0295(executed_count_str), &raw mut end, 10);
                rt::check!(
                    *__errno_location() == 0
                        && end as *const i8 != <basic_string<i8>>::__Cr_c_str_const_e0295(executed_count_str),
                    V8_Fatal,
                    c"errno == 0 && end != executed_count_str.c_str()"
                );
                let block_count = unordered_map_string_41e4::__Cr_op_index_string_ref_d34e2(
                    LeakyObject::<unordered_map_string_41e4, 40>::base_get_79fc9(EnsureInitProfileData_data.p()),
                    builtin_name,
                );
                ProfileDataFromFileInternal::AddBlockExecutionCount(block_count, block_id as usize, executed_count);
                rt::check!(
                    ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)),
                    V8_Fatal,
                    c"line_stream.eof()"
                );
            } else if op_eq_i8_char_traits_i8_allocator_i8(token, kBuiltinHashMarker.p() as *const i8) {
                // Any line starting with kBuiltinHashMarker is a function hash record.
                // As defined by V8FileLogger::BuiltinHashEvent, the format is:
                //   literal kBuiltinHashMarker , builtin_name , hash
                rt::local!(builtin_name, basic_string<i8>);
                <basic_string<i8>>::ctor(builtin_name);
                let _builtin_name_3 = rt::guard(builtin_name);
                rt::check!(
                    !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                        getline_i8_char_traits_i8_allocator_i8_i8(
                            line_stream as *mut istream,
                            builtin_name,
                            b',' as i8
                        ),
                        -3
                    )),
                    V8_Fatal,
                    c"std::getline(line_stream, builtin_name, ',')"
                );
                getline_i8_char_traits_i8_allocator_i8_i8(line_stream as *mut istream, token, b',' as i8);
                rt::check!(
                    ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)),
                    V8_Fatal,
                    c"line_stream.eof()"
                );
                let mut end: *mut i8 = std::ptr::null_mut::<i8>();
                let hash = strtol(<basic_string<i8>>::__Cr_c_str_const_e0295(token), &raw mut end, 0) as i32;
                rt::check!(
                    *__errno_location() == 0 && end as *const i8 != <basic_string<i8>>::__Cr_c_str_const_e0295(token),
                    V8_Fatal,
                    c"errno == 0 && end != token.c_str()"
                );
                let hints_and_hash = unordered_map_string_41e4::__Cr_op_index_string_ref_d34e2(
                    LeakyObject::<unordered_map_string_41e4, 40>::base_get_79fc9(EnsureInitProfileData_data.p()),
                    builtin_name,
                );
                // We allow concatenating data from several Isolates, but expect them all
                // to be running the same build. Any file with mismatched hashes for a
                // function is considered ill-formed.
                rt::check!(
                    !ProfileDataFromFileInternal::hash_has_value(hints_and_hash)
                        || ProfileDataFromFile::hash(hints_and_hash as *const ProfileDataFromFile) == hash,
                    V8_Fatal,
                    c"hints_and_hash.hash_has_value() implies hints_and_hash.hash() == hash"
                );
                ProfileDataFromFileInternal::set_hash(hints_and_hash, hash);
            }
        }
    }
    let range_1 = LeakyObject::<unordered_map_string_41e4, 40>::base_get_79fc9(EnsureInitProfileData_data.p());
    let mut begin_1 = unordered_map_string_41e4::begin(range_1);
    let end_1 = unordered_map_string_41e4::end(range_1);
    while !__Cr_op_eq_T_T_95895::<basic_string<i8>, ProfileDataFromFileInternal>(begin_1, end_1) {
        let pair = begin_1.op_deref() as *const pair_const_string_757d;
        // Every function is required to have a hash in the log.
        rt::check!(
            ProfileDataFromFileInternal::hash_has_value(&raw const (*pair).second),
            V8_Fatal,
            c"pair.second.hash_has_value()"
        );
        __hash_map_iterator::<__hash_iterator_97db>::op_inc(&raw mut begin_1);
    }
    LeakyObject::<unordered_map_string_41e4, 40>::base_get_79fc9(EnsureInitProfileData_data.p())
}

#[cfg(feature = "builtins")]
pub static EnsureInitProfileData_data: rt::Global<LeakyObject<unordered_map_string_41e4, 40>> = rt::Global::zeroed();

pub static EnsureInitProfileData_data_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static EnsureInitProfileData_initialized: rt::Global<bool> = rt::Global::new(false);

impl ProfileDataFromFile {
    /// Load basic block profiling data for the builtin with the given name, if
    /// such data exists. The returned vector is indexed by block ID, and its
    /// values are the number of times each block was executed while profiling.
    #[cfg(feature = "builtins")]
    pub unsafe fn TryRead(name: *const i8) -> *const Self {
        let data = EnsureInitProfileData();
        let it: __hash_map_const_iterator<__hash_const_iterator_eeb8> = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), name, rt::zeroed!(allocator<i8>));
            unordered_map_string_41e4::__Cr_find_string_ref_const_50d79(data, t_1.live())
        };
        (if __Cr_op_eq_T_T_7a4cb::<basic_string<i8>, ProfileDataFromFileInternal>(
            it,
            unordered_map_string_41e4::end_const(data),
        ) {
            std::ptr::null::<ProfileDataFromFileInternal>()
        } else {
            &raw const (*it.op_arrow()).second
        }) as *const Self
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileDataFromFile {
    pub hash_: i32,
    /// Branch hints, indicated by true or false to reflect the hinted result of
    /// the branch condition. The vector is indexed by the basic block ids of
    /// the two destinations of the branch.
    pub block_hints_by_id: map_pair_usize_usize_bool,
    pub executed_count_: unordered_map_usize_usize,
}

impl ProfileDataFromFile {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).hash_ = 0;
        map_pair_usize_usize_bool::ctor(&raw mut (*this).block_hints_by_id);
        (*this).executed_count_ = unordered_map_usize_usize::new();
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_usize_usize::__Cr_dtor_0fbf7(&raw mut (*this).executed_count_);
        map_pair_usize_usize_bool::__Cr_dtor_d75ed(&raw mut (*this).block_hints_by_id);
    }

    /// A hash of the function's Graph before scheduling. Allows us to avoid using
    /// profiling data if the function has been changed.
    #[inline]
    pub unsafe fn hash(this: *const Self) -> i32 { (*this).hash_ }

    /// Returns the hint for a pair of blocks with the given IDs.
    #[inline]
    pub unsafe fn GetHint(this: *const Self, true_block_id: usize, false_block_id: usize) -> BranchHint {
        let it = map_pair_usize_usize_bool::find_pair_usize_usize_ref(
            &raw const (*this).block_hints_by_id,
            &__Cr_make_pair_T_T_525_9be21::<usize, usize>(true_block_id, false_block_id),
        );
        if __Cr_op_ne_T_T_02a41::<
            pair<usize, usize>,
            bool,
            __Cr___tree_node_c55ed<__value_type_pair_usize_usize_bool, pair_const_pair_usize_usize_bool>,
        >(
            it,
            map_pair_usize_usize_bool::end_const::<
                __Cr___tree_node_c55ed<__value_type_pair_usize_usize_bool, pair_const_pair_usize_usize_bool>,
            >(&raw const (*this).block_hints_by_id),
        ) {
            return if (*__map_const_iterator::<__tree_const_iterator_b3e7>::__Cr_op_arrow_const_d574b(&raw const it))
                .second
            {
                branch_hint::kTrue
            } else {
                branch_hint::kFalse
            };
        }
        branch_hint::kNone
    }

    #[inline]
    pub unsafe fn GetExecutedCount(this: *const Self, block_id: usize) -> usize {
        if unordered_map_usize_usize::count_usize_ref(&raw const (*this).executed_count_, &raw const block_id) == 0 {
            return 0;
        }
        *unordered_map_usize_usize::at_usize_ref(&raw const (*this).executed_count_, &raw const block_id)
    }
}

// The following strings can't be static members of ProfileDataFromFile until
// C++ 17; see https://stackoverflow.com/q/8016780/839379 . So for now we use a
// namespace.

/// Any line in a v8.log beginning with this string represents a basic block
/// counter.
pub static kBlockCounterMarker: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"block"));

/// Any line in the profile beginning with this string represents a basic block
/// branch hint.
pub static kBlockHintMarker: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"block_hint"));

/// Any line in a v8.log beginning with this string represents the hash of the
/// function Graph for a builtin.
pub static kBuiltinHashMarker: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"builtin_hash"));
