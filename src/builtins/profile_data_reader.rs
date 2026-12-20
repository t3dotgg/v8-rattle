// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/profile-data-reader.cc, src/builtins/profile-data-reader.h

use crate::imports::{__errno_location, strtol, strtoul};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::{getline_i8_char_traits_i8_allocator_i8, getline_i8_char_traits_i8_allocator_i8_i8, istream};
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, string};
use crate::lib::unordered_map::unordered_map_usize_usize;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::common::globals::{BranchHint, branch_hint};
use crate::src::copies::base::logging::CmpLTImpl_usize_i32;
use crate::src::copies::lib::__utility::pair::__Cr_make_pair_usize_ref_usize_ref_usize_ref_usize_ref_525_b3765;
use crate::src::copies::lib::map::{
    __map_const_iterator_2991, map_pair_usize_usize_bool, op_ne___map_const_iterator_2991_ref,
};
use crate::src::copies::lib::sstream::istringstream;
use crate::src::flags::flags::v8_flags;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::lib::__utility::pair::{make_pair_pair_usize_usize_bool, pair_const_string_757d};
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::lib::unordered_map::{
    __hash_map_const_iterator_9f10, __hash_map_iterator_b413, op_eq, op_eq___hash_map_const_iterator_9f10_ref,
    unordered_map_string_41e4,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::base::lazy_instance::LeakyObject_5c5f;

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
            &mut make_pair_pair_usize_usize_bool(
                __Cr_make_pair_usize_ref_usize_ref_usize_ref_usize_ref_525_b3765(true_block_id, false_block_id),
                hint != 0,
            ),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn AddBlockExecutionCount(this: *mut Self, mut block_id: usize, mut executed_count: usize) {
        unordered_map_usize_usize::emplace_usize_ref_usize_ref(
            &raw mut (*this).base.executed_count_,
            &raw mut block_id,
            &raw mut executed_count,
        );
    }
}

#[cfg(feature = "builtins")]
pub unsafe fn EnsureInitProfileData() -> *const unordered_map_string_41e4 {
    if EnsureInitProfileData_data_guard.begin() {
        LeakyObject_5c5f::ctor(EnsureInitProfileData_data.p());
        EnsureInitProfileData_data_guard.end();
    }
    if *EnsureInitProfileData_initialized.p() {
        return LeakyObject_5c5f::get(EnsureInitProfileData_data.p());
    }
    *EnsureInitProfileData_initialized.p() = true;
    let filename: *const i8 = (*v8_flags.p()).turbo_profiling_input.to_i8_ptr();
    if filename.is_null() {
        return LeakyObject_5c5f::get(EnsureInitProfileData_data.p());
    }
    rt::large!(file, ifstream);
    ifstream::ctor(file, filename, ios_base::in_);
    let _file = rt::guard(file);
    rt::check!(ios::good(rt::virtual_base_const::<ifstream, ios>(file, -3)), V8_Fatal, c"Can't read log file");
    {
        let mut line = rt::room!(string);
        string::ctor(&raw mut line);
        let _line = rt::guard(&raw mut line);
        while ios::to_bool(rt::virtual_base_const::<istream, ios>(
            getline_i8_char_traits_i8_allocator_i8(file as *mut istream, &raw mut line),
            -3,
        )) {
            let mut token = rt::room!(string);
            string::ctor(&raw mut token);
            let _token = rt::guard(&raw mut token);
            rt::large!(line_stream, istringstream);
            istringstream::__Cr_ctor_string_ref_u32_1dc80(line_stream, &raw const line, ios_base::in_);
            let _line_stream = rt::guard(line_stream);
            if ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                getline_i8_char_traits_i8_allocator_i8_i8(line_stream as *mut istream, &raw mut token, b',' as i8),
                -3,
            )) {
                continue;
            }
            if op_eq_i8_char_traits_i8_allocator_i8(&raw const token, kBlockHintMarker.p() as *const i8) {
                // Any line starting with kBlockHintMarker is a basic block branch hint.
                // The format is:
                //   literal kBlockHintMarker , builtin_name , true_id , false_id , hint
                let mut builtin_name = rt::room!(string);
                string::ctor(&raw mut builtin_name);
                let _builtin_name = rt::guard(&raw mut builtin_name);
                rt::check!(
                    !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                        getline_i8_char_traits_i8_allocator_i8_i8(
                            line_stream as *mut istream,
                            &raw mut builtin_name,
                            b',' as i8
                        ),
                        -3
                    )),
                    V8_Fatal,
                    c"std::getline(line_stream, builtin_name, ',')"
                );
                rt::check!(
                    !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                        getline_i8_char_traits_i8_allocator_i8_i8(
                            line_stream as *mut istream,
                            &raw mut token,
                            b',' as i8
                        ),
                        -3
                    )),
                    V8_Fatal,
                    c"std::getline(line_stream, token, ',')"
                );
                let mut end: *mut i8 = std::ptr::null_mut::<i8>();
                *__errno_location() = 0;
                let true_id = strtoul(string::c_str(&raw const token), &raw mut end, 0) as u32;
                rt::check!(
                    *__errno_location() == 0 && end as *const i8 != string::c_str(&raw const token),
                    V8_Fatal,
                    c"errno == 0 && end != token.c_str()"
                );
                rt::check!(
                    !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                        getline_i8_char_traits_i8_allocator_i8_i8(
                            line_stream as *mut istream,
                            &raw mut token,
                            b',' as i8
                        ),
                        -3
                    )),
                    V8_Fatal,
                    c"std::getline(line_stream, token, ',')"
                );
                let false_id = strtoul(string::c_str(&raw const token), &raw mut end, 0) as u32;
                rt::check!(
                    *__errno_location() == 0 && end as *const i8 != string::c_str(&raw const token),
                    V8_Fatal,
                    c"errno == 0 && end != token.c_str()"
                );
                getline_i8_char_traits_i8_allocator_i8_i8(line_stream as *mut istream, &raw mut token, b',' as i8);
                rt::check!(
                    ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)),
                    V8_Fatal,
                    c"line_stream.eof()"
                );
                let hint = strtoul(string::c_str(&raw const token), &raw mut end, 10);
                rt::check!(
                    *__errno_location() == 0 && end as *const i8 != string::c_str(&raw const token),
                    V8_Fatal,
                    c"errno == 0 && end != token.c_str()"
                );
                let hints_and_hash: *mut ProfileDataFromFileInternal = unordered_map_string_41e4::op_index(
                    LeakyObject_5c5f::get(EnsureInitProfileData_data.p()),
                    &raw const builtin_name,
                );
                // Only the first hint for each branch will be used.
                ProfileDataFromFileInternal::AddHintToBlock(hints_and_hash, true_id as usize, false_id as usize, hint);
                rt::check!(
                    ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)),
                    V8_Fatal,
                    c"line_stream.eof()"
                );
            } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const token, kBlockCounterMarker.p() as *const i8) {
                // Any line starting with kBlockCounterMarker is a basic block execution
                // count. The format is:
                //   literal kBlockCounterMarker , builtin_name , block_id , count
                let mut builtin_name = rt::room!(string);
                string::ctor(&raw mut builtin_name);
                let _builtin_name_2 = rt::guard(&raw mut builtin_name);
                rt::check!(
                    !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                        getline_i8_char_traits_i8_allocator_i8_i8(
                            line_stream as *mut istream,
                            &raw mut builtin_name,
                            b',' as i8
                        ),
                        -3
                    )),
                    V8_Fatal,
                    c"std::getline(line_stream, builtin_name, ',')"
                );
                let mut block_id_str = rt::room!(string);
                string::ctor(&raw mut block_id_str);
                let _block_id_str = rt::guard(&raw mut block_id_str);
                rt::check!(
                    !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                        getline_i8_char_traits_i8_allocator_i8_i8(
                            line_stream as *mut istream,
                            &raw mut block_id_str,
                            b',' as i8
                        ),
                        -3
                    )),
                    V8_Fatal,
                    c"std::getline(line_stream, block_id_str, ',')"
                );
                let mut end: *mut i8 = std::ptr::null_mut::<i8>();
                *__errno_location() = 0;
                let block_id = strtoul(string::c_str(&raw const block_id_str), &raw mut end, 10) as u32;
                let _cmp = CmpEQImpl_i32_i32(*__errno_location(), 0);
                rt::check!(_cmp, V8_Fatal, c"(*__errno_location ()) == 0");
                let mut executed_count_str = rt::room!(string);
                string::ctor(&raw mut executed_count_str);
                let _executed_count_str = rt::guard(&raw mut executed_count_str);
                rt::check!(
                    !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                        getline_i8_char_traits_i8_allocator_i8_i8(
                            line_stream as *mut istream,
                            &raw mut executed_count_str,
                            b',' as i8
                        ),
                        -3
                    )),
                    V8_Fatal,
                    c"std::getline(line_stream, executed_count_str, ',')"
                );
                let executed_count = strtoul(string::c_str(&raw const executed_count_str), &raw mut end, 10);
                rt::check!(
                    *__errno_location() == 0 && end as *const i8 != string::c_str(&raw const executed_count_str),
                    V8_Fatal,
                    c"errno == 0 && end != executed_count_str.c_str()"
                );
                let block_count: *mut ProfileDataFromFileInternal = unordered_map_string_41e4::op_index(
                    LeakyObject_5c5f::get(EnsureInitProfileData_data.p()),
                    &raw const builtin_name,
                );
                ProfileDataFromFileInternal::AddBlockExecutionCount(block_count, block_id as usize, executed_count);
                rt::check!(
                    ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)),
                    V8_Fatal,
                    c"line_stream.eof()"
                );
            } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const token, kBuiltinHashMarker.p() as *const i8) {
                // Any line starting with kBuiltinHashMarker is a function hash record.
                // As defined by V8FileLogger::BuiltinHashEvent, the format is:
                //   literal kBuiltinHashMarker , builtin_name , hash
                let mut builtin_name = rt::room!(string);
                string::ctor(&raw mut builtin_name);
                let _builtin_name_3 = rt::guard(&raw mut builtin_name);
                rt::check!(
                    !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                        getline_i8_char_traits_i8_allocator_i8_i8(
                            line_stream as *mut istream,
                            &raw mut builtin_name,
                            b',' as i8
                        ),
                        -3
                    )),
                    V8_Fatal,
                    c"std::getline(line_stream, builtin_name, ',')"
                );
                getline_i8_char_traits_i8_allocator_i8_i8(line_stream as *mut istream, &raw mut token, b',' as i8);
                rt::check!(
                    ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)),
                    V8_Fatal,
                    c"line_stream.eof()"
                );
                let mut end: *mut i8 = std::ptr::null_mut::<i8>();
                let hash = strtol(string::c_str(&raw const token), &raw mut end, 0) as i32;
                rt::check!(
                    *__errno_location() == 0 && end as *const i8 != string::c_str(&raw const token),
                    V8_Fatal,
                    c"errno == 0 && end != token.c_str()"
                );
                let hints_and_hash: *mut ProfileDataFromFileInternal = unordered_map_string_41e4::op_index(
                    LeakyObject_5c5f::get(EnsureInitProfileData_data.p()),
                    &raw const builtin_name,
                );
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
    let range_1: *mut unordered_map_string_41e4 = LeakyObject_5c5f::get(EnsureInitProfileData_data.p());
    let mut begin_1 = unordered_map_string_41e4::begin(range_1);
    let end_1 = unordered_map_string_41e4::end(range_1);
    while !op_eq(begin_1, end_1) {
        let pair: *const pair_const_string_757d = begin_1.op_deref();
        rt::check!(
            ProfileDataFromFileInternal::hash_has_value(&raw const (*pair).second),
            V8_Fatal,
            c"pair.second.hash_has_value()"
        );
        __hash_map_iterator_b413::op_inc(&raw mut begin_1);
    }
    LeakyObject_5c5f::get(EnsureInitProfileData_data.p())
}

#[cfg(feature = "builtins")]
pub static EnsureInitProfileData_data: rt::Global<LeakyObject_5c5f> = rt::Global::zeroed();

pub static EnsureInitProfileData_data_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static EnsureInitProfileData_initialized: rt::Global<bool> = rt::Global::new(false);

impl ProfileDataFromFile {
    #[cfg(feature = "builtins")]
    pub unsafe fn TryRead(name: *const i8) -> *const Self {
        let data: *const unordered_map_string_41e4 = EnsureInitProfileData();
        let it: __hash_map_const_iterator_9f10 = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), name, rt::zeroed!(allocator_i8));
            unordered_map_string_41e4::find(data, t_1.live())
        };
        (if op_eq___hash_map_const_iterator_9f10_ref(it, unordered_map_string_41e4::end_const(data)) {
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
    // Branch hints, indicated by true or false to reflect the hinted result of
    // the branch condition. The vector is indexed by the basic block ids of
    // the two destinations of the branch.
    pub block_hints_by_id: map_pair_usize_usize_bool,
    pub executed_count_: unordered_map_usize_usize,
}

impl ProfileDataFromFile {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).hash_ = 0;
        map_pair_usize_usize_bool::ctor(&raw mut (*this).block_hints_by_id);
        (*this).executed_count_ = unordered_map_usize_usize::__Cr_new_d8524();
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_usize_usize::__Cr_dtor_dd96a(&raw mut (*this).executed_count_);
        map_pair_usize_usize_bool::dtor(&raw mut (*this).block_hints_by_id);
    }

    // A hash of the function's Graph before scheduling. Allows us to avoid using
    // profiling data if the function has been changed.
    #[inline]
    pub unsafe fn hash(this: *const Self) -> i32 { (*this).hash_ }

    // Returns the hint for a pair of blocks with the given IDs.
    #[inline]
    pub unsafe fn GetHint(this: *const Self, true_block_id: usize, false_block_id: usize) -> BranchHint {
        let it = map_pair_usize_usize_bool::find(
            &raw const (*this).block_hints_by_id,
            &__Cr_make_pair_usize_ref_usize_ref_usize_ref_usize_ref_525_b3765(true_block_id, false_block_id),
        );
        if op_ne___map_const_iterator_2991_ref(it, map_pair_usize_usize_bool::end(&raw const (*this).block_hints_by_id))
        {
            return if (*__map_const_iterator_2991::op_arrow(&raw const it)).second {
                branch_hint::kTrue
            } else {
                branch_hint::kFalse
            };
        }
        branch_hint::kNone
    }

    #[inline]
    pub unsafe fn GetExecutedCount(this: *const Self, block_id: usize) -> usize {
        if unordered_map_usize_usize::count(&raw const (*this).executed_count_, &raw const block_id) == 0 {
            return 0;
        }
        *unordered_map_usize_usize::at(&raw const (*this).executed_count_, &raw const block_id)
    }
}

// Any line in a v8.log beginning with this string represents a basic block
// counter.
pub static kBlockCounterMarker: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"block"));

// Any line in the profile beginning with this string represents a basic block
// branch hint.
pub static kBlockHintMarker: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"block_hint"));

// Any line in a v8.log beginning with this string represents the hash of the
// function Graph for a builtin.
pub static kBuiltinHashMarker: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"builtin_hash"));
