// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/profile-data-reader.cc, src/builtins/profile-data-reader.h

use crate::copies::lib::istream::{basic_istream, getline, getline_with_dlm};
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::imports::{__errno_location, strtol, strtoul};
use crate::lib::fstream::basic_ifstream;
use crate::lib::hash_table::{HashConstIteratorString_5, HashIteratorString_14};
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::map::{MapBoolUsizePair, __map_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::{AllocatorUsizePairValueTypeTreeNodeBool, allocator};
use crate::lib::string::{basic_string, eq_str};
use crate::lib::tree::{TreeConstIteratorUsizePairValueTypeBool, __tree_node};
use crate::lib::unordered_map::{
    UnorderedMapProfileDataFromFileInternal, UnorderedMapUsizeUsize, __hash_map_const_iterator, __hash_map_iterator,
    eq, eq_hash_const_iterator,
};
use crate::lib::utility::{PairStringBasicStringConstProfileDataFromFileInternal, PairUsizePairConstBool, make_pair, pair};
use crate::opaque::ValueTypeBool;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{check, check_eq, check_implies, check_with_msg, v8_fatal};
use crate::src::common::globals::BranchHint;
#[cfg(feature = "v8")]
use crate::src::copies::base::logging::cmp_lt_impl_usize;
#[cfg(feature = "v8")]
use crate::src::copies::lib::sstream::basic_istringstream;
#[cfg(feature = "v8")]
use crate::src::flags::flags::V8_FLAGS;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileDataFromFile {
    pub hash: i32,
    /// Branch hints, indicated by true or false to reflect the hinted result of
    /// the branch condition. The vector is indexed by the basic block ids of
    /// the two destinations of the branch.
    pub block_hints_by_id: MapBoolUsizePair,
    pub executed_count: UnorderedMapUsizeUsize,
}

impl ProfileDataFromFile {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).hash = 0;
        MapBoolUsizePair::construct(&raw mut (*this).block_hints_by_id);
        (*this).executed_count = UnorderedMapUsizeUsize::new();
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapUsizeUsize::destroy(&raw mut (*this).executed_count);
        MapBoolUsizePair::destroy_4::<AllocatorUsizePairValueTypeTreeNodeBool>(&raw mut (*this).block_hints_by_id);
    }

    /// A hash of the function's Graph before scheduling. Allows us to avoid using
    /// profiling data if the function has been changed.
    #[inline]
    pub unsafe fn hash(this: *const Self) -> i32 { (*this).hash }

    /// Returns the hint for a pair of blocks with the given IDs.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn get_hint(this: *const Self, true_block_id: usize, false_block_id: usize) -> BranchHint {
        let it = MapBoolUsizePair::find_const(
            &raw const (*this).block_hints_by_id,
            &make_pair::<usize, usize>(true_block_id, false_block_id),
        );
        if ne_tree_const_iterator::<pair<usize, usize>, bool, __tree_node<ValueTypeBool, PairUsizePairConstBool>>(
            it,
            MapBoolUsizePair::end_const(&raw const (*this).block_hints_by_id),
        ) {
            return if (*__map_const_iterator::<TreeConstIteratorUsizePairValueTypeBool>::arrow(&raw const it)).second {
                BranchHint::True
            } else {
                BranchHint::False
            };
        }
        BranchHint::None
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn get_executed_count(this: *const Self, block_id: usize) -> usize {
        if UnorderedMapUsizeUsize::count(&raw const (*this).executed_count, &raw const block_id) == 0 {
            return 0;
        }
        *UnorderedMapUsizeUsize::at_const(&raw const (*this).executed_count, &raw const block_id)
    }
}

// The following strings can't be static members of ProfileDataFromFile until
// C++ 17; see https://stackoverflow.com/q/8016780/839379 . So for now we use a
// namespace.

/// Any line in a v8.log beginning with this string represents a basic block
/// counter.
pub static BLOCK_COUNTER_MARKER: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"block"));

/// Any line in the profile beginning with this string represents a basic block
/// branch hint.
pub static BLOCK_HINT_MARKER: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"block_hint"));

/// Any line in a v8.log beginning with this string represents the hash of the
/// function Graph for a builtin.
pub static BUILTIN_HASH_MARKER: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"builtin_hash"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileDataFromFileInternal {
    pub base: ProfileDataFromFile,
    pub hash_has_value: bool,
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self);
}

impl ProfileDataFromFileInternal {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ProfileDataFromFile::construct(this as *mut ProfileDataFromFile);
        (*this).hash_has_value = false;
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ProfileDataFromFile::destroy(this as *mut ProfileDataFromFile); }
}

#[cfg(feature = "builtins")]
impl Construct for ProfileDataFromFileInternal {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { ProfileDataFromFileInternal::construct(this) }
}

#[cfg(feature = "builtins")]
impl Destroy<(), (), (), 0, 0, 0> for ProfileDataFromFileInternal {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ProfileDataFromFileInternal::destroy(this) }
}

impl ProfileDataFromFileInternal {
    #[inline]
    pub unsafe fn hash_has_value(this: *const Self) -> bool { (*this).hash_has_value }

    #[inline]
    pub unsafe fn set_hash(this: *mut Self, hash: i32) {
        (*this).base.hash = hash;
        (*this).hash_has_value = true;
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn add_hint_to_block(this: *mut Self, true_block_id: usize, false_block_id: usize, hint: usize) {
        let _cmp = cmp_lt_impl_usize(hint, 2);
        rt::check!(_cmp, v8_fatal, c"hint < 2");
        MapBoolUsizePair::insert(
            &raw mut (*this).base.block_hints_by_id,
            &mut make_pair::<pair<usize, usize>, bool>(
                make_pair::<usize, usize>(true_block_id, false_block_id),
                hint != 0,
            ),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn add_block_execution_count(this: *mut Self, mut block_id: usize, mut executed_count: usize) {
        UnorderedMapUsizeUsize::emplace::<*mut usize, *mut usize, *mut usize, *mut usize>(
            &raw mut (*this).base.executed_count,
            &raw mut block_id,
            &raw mut executed_count,
        );
    }
}

#[cfg(feature = "builtins")]
pub unsafe fn ensure_init_profile_data() -> *const UnorderedMapProfileDataFromFileInternal {
    if ENSURE_INIT_PROFILE_DATA_DATA_GUARD.begin() {
        LeakyObject::<UnorderedMapProfileDataFromFileInternal>::construct_2(ENSURE_INIT_PROFILE_DATA_DATA.p());
        ENSURE_INIT_PROFILE_DATA_DATA_GUARD.end();
    }
    if *ENSURE_INIT_PROFILE_DATA_INITIALIZED.p() {
        return LeakyObject::<UnorderedMapProfileDataFromFileInternal>::get(ENSURE_INIT_PROFILE_DATA_DATA.p());
    }
    *ENSURE_INIT_PROFILE_DATA_INITIALIZED.p() = true;
    let filename = (*V8_FLAGS.p()).turbo_profiling_input.to_str();
    if filename.is_null() {
        return LeakyObject::<UnorderedMapProfileDataFromFileInternal>::get(ENSURE_INIT_PROFILE_DATA_DATA.p());
    }
    rt::object!(file = basic_ifstream::construct_with_s(filename, ios_base::IN));
    check_with_msg!(
        basic_ios::good(rt::virtual_base_const::<basic_ifstream, basic_ios>(file, -3)),
        c"Can't read log file"
    );
    {
        rt::object!(basic_string<i8>, line = <basic_string<i8>>::construct());
        while basic_ios::to_bool(rt::virtual_base_const::<basic_istream, basic_ios>(
            getline(file as *mut basic_istream, line),
            -3,
        )) {
            rt::object!(basic_string<i8>, token = <basic_string<i8>>::construct());
            rt::object!(line_stream = basic_istringstream::construct(line, ios_base::IN));
            if basic_ios::not(rt::virtual_base_const::<basic_istream, basic_ios>(
                getline_with_dlm(line_stream as *mut basic_istream, token, b',' as i8),
                -3,
            )) {
                continue;
            }
            if eq_str(token, BLOCK_HINT_MARKER.p() as *const i8) {
                // Any line starting with BLOCK_HINT_MARKER is a basic block branch hint.
                // The format is:
                //   literal BLOCK_HINT_MARKER , builtin_name , true_id , false_id , hint
                rt::object!(basic_string<i8>, builtin_name = <basic_string<i8>>::construct());
                rt::check!(
                    !basic_ios::not(rt::virtual_base_const::<basic_istream, basic_ios>(
                        getline_with_dlm(line_stream as *mut basic_istream, builtin_name, b',' as i8),
                        -3
                    )),
                    v8_fatal,
                    c"std::getline(line_stream, builtin_name, ',')"
                );
                rt::check!(
                    !basic_ios::not(rt::virtual_base_const::<basic_istream, basic_ios>(
                        getline_with_dlm(line_stream as *mut basic_istream, token, b',' as i8),
                        -3
                    )),
                    v8_fatal,
                    c"std::getline(line_stream, token, ',')"
                );
                let mut end: *mut i8 = std::ptr::null_mut::<i8>();
                *__errno_location() = 0;
                let true_id = strtoul(<basic_string<i8>>::c_str(token), &raw mut end, 0) as u32;
                check!(
                    *__errno_location() == 0 && end as *const i8 != <basic_string<i8>>::c_str(token),
                    c"errno == 0 && end != token.c_str()"
                );
                rt::check!(
                    !basic_ios::not(rt::virtual_base_const::<basic_istream, basic_ios>(
                        getline_with_dlm(line_stream as *mut basic_istream, token, b',' as i8),
                        -3
                    )),
                    v8_fatal,
                    c"std::getline(line_stream, token, ',')"
                );
                let false_id = strtoul(<basic_string<i8>>::c_str(token), &raw mut end, 0) as u32;
                check!(
                    *__errno_location() == 0 && end as *const i8 != <basic_string<i8>>::c_str(token),
                    c"errno == 0 && end != token.c_str()"
                );
                getline_with_dlm(line_stream as *mut basic_istream, token, b',' as i8);
                check!(
                    basic_ios::eof(rt::virtual_base_const::<basic_istringstream, basic_ios>(line_stream, -3)),
                    c"line_stream.eof()"
                );
                let hint = strtoul(<basic_string<i8>>::c_str(token), &raw mut end, 10);
                check!(
                    *__errno_location() == 0 && end as *const i8 != <basic_string<i8>>::c_str(token),
                    c"errno == 0 && end != token.c_str()"
                );
                let hints_and_hash = UnorderedMapProfileDataFromFileInternal::index(
                    LeakyObject::<UnorderedMapProfileDataFromFileInternal>::get(ENSURE_INIT_PROFILE_DATA_DATA.p()),
                    builtin_name,
                );
                // Only the first hint for each branch will be used.
                ProfileDataFromFileInternal::add_hint_to_block(
                    hints_and_hash,
                    true_id as usize,
                    false_id as usize,
                    hint,
                );
                check!(
                    basic_ios::eof(rt::virtual_base_const::<basic_istringstream, basic_ios>(line_stream, -3)),
                    c"line_stream.eof()"
                );
            } else if eq_str(token, BLOCK_COUNTER_MARKER.p() as *const i8) {
                // Any line starting with BLOCK_COUNTER_MARKER is a basic block execution
                // count. The format is:
                //   literal BLOCK_COUNTER_MARKER , builtin_name , block_id , count
                rt::object!(basic_string<i8>, builtin_name = <basic_string<i8>>::construct());
                rt::check!(
                    !basic_ios::not(rt::virtual_base_const::<basic_istream, basic_ios>(
                        getline_with_dlm(line_stream as *mut basic_istream, builtin_name, b',' as i8),
                        -3
                    )),
                    v8_fatal,
                    c"std::getline(line_stream, builtin_name, ',')"
                );
                rt::object!(basic_string<i8>, block_id_str = <basic_string<i8>>::construct());
                rt::check!(
                    !basic_ios::not(rt::virtual_base_const::<basic_istream, basic_ios>(
                        getline_with_dlm(line_stream as *mut basic_istream, block_id_str, b',' as i8),
                        -3
                    )),
                    v8_fatal,
                    c"std::getline(line_stream, block_id_str, ',')"
                );
                let mut end: *mut i8 = std::ptr::null_mut::<i8>();
                *__errno_location() = 0;
                let block_id = strtoul(<basic_string<i8>>::c_str(block_id_str), &raw mut end, 10) as u32;
                check_eq!(*__errno_location(), 0, c"(*__errno_location ()) == 0");
                rt::object!(basic_string<i8>, executed_count_str = <basic_string<i8>>::construct());
                rt::check!(
                    !basic_ios::not(rt::virtual_base_const::<basic_istream, basic_ios>(
                        getline_with_dlm(line_stream as *mut basic_istream, executed_count_str, b',' as i8),
                        -3
                    )),
                    v8_fatal,
                    c"std::getline(line_stream, executed_count_str, ',')"
                );
                let executed_count = strtoul(<basic_string<i8>>::c_str(executed_count_str), &raw mut end, 10);
                check!(
                    *__errno_location() == 0 && end as *const i8 != <basic_string<i8>>::c_str(executed_count_str),
                    c"errno == 0 && end != executed_count_str.c_str()"
                );
                let block_count = UnorderedMapProfileDataFromFileInternal::index(
                    LeakyObject::<UnorderedMapProfileDataFromFileInternal>::get(ENSURE_INIT_PROFILE_DATA_DATA.p()),
                    builtin_name,
                );
                ProfileDataFromFileInternal::add_block_execution_count(block_count, block_id as usize, executed_count);
                check!(
                    basic_ios::eof(rt::virtual_base_const::<basic_istringstream, basic_ios>(line_stream, -3)),
                    c"line_stream.eof()"
                );
            } else if eq_str(token, BUILTIN_HASH_MARKER.p() as *const i8) {
                // Any line starting with BUILTIN_HASH_MARKER is a function hash record.
                // As defined by V8FileLogger::BuiltinHashEvent, the format is:
                //   literal BUILTIN_HASH_MARKER , builtin_name , hash
                rt::object!(basic_string<i8>, builtin_name = <basic_string<i8>>::construct());
                rt::check!(
                    !basic_ios::not(rt::virtual_base_const::<basic_istream, basic_ios>(
                        getline_with_dlm(line_stream as *mut basic_istream, builtin_name, b',' as i8),
                        -3
                    )),
                    v8_fatal,
                    c"std::getline(line_stream, builtin_name, ',')"
                );
                getline_with_dlm(line_stream as *mut basic_istream, token, b',' as i8);
                check!(
                    basic_ios::eof(rt::virtual_base_const::<basic_istringstream, basic_ios>(line_stream, -3)),
                    c"line_stream.eof()"
                );
                let mut end: *mut i8 = std::ptr::null_mut::<i8>();
                let hash = strtol(<basic_string<i8>>::c_str(token), &raw mut end, 0) as i32;
                check!(
                    *__errno_location() == 0 && end as *const i8 != <basic_string<i8>>::c_str(token),
                    c"errno == 0 && end != token.c_str()"
                );
                let hints_and_hash = UnorderedMapProfileDataFromFileInternal::index(
                    LeakyObject::<UnorderedMapProfileDataFromFileInternal>::get(ENSURE_INIT_PROFILE_DATA_DATA.p()),
                    builtin_name,
                );
                // We allow concatenating data from several Isolates, but expect them all
                // to be running the same build. Any file with mismatched hashes for a
                // function is considered ill-formed.
                check_implies!(
                    ProfileDataFromFileInternal::hash_has_value(hints_and_hash),
                    ProfileDataFromFile::hash(hints_and_hash as *const ProfileDataFromFile) == hash,
                    c"hints_and_hash.hash_has_value() implies hints_and_hash.hash() == hash"
                );
                ProfileDataFromFileInternal::set_hash(hints_and_hash, hash);
            }
        }
    }
    let range = LeakyObject::<UnorderedMapProfileDataFromFileInternal>::get(ENSURE_INIT_PROFILE_DATA_DATA.p());
    let mut begin = UnorderedMapProfileDataFromFileInternal::begin(range);
    let mut end = UnorderedMapProfileDataFromFileInternal::end(range);
    while !eq::<basic_string<i8>, ProfileDataFromFileInternal>(begin, end) {
        let pair = begin.deref() as *const PairStringBasicStringConstProfileDataFromFileInternal;
        // Every function is required to have a hash in the log.
        check!(ProfileDataFromFileInternal::hash_has_value(&raw const (*pair).second), c"pair.second.hash_has_value()");
        __hash_map_iterator::<HashIteratorString_14>::inc(&raw mut begin);
    }
    LeakyObject::<UnorderedMapProfileDataFromFileInternal>::get(ENSURE_INIT_PROFILE_DATA_DATA.p())
}

#[cfg(feature = "builtins")]
pub static ENSURE_INIT_PROFILE_DATA_DATA: rt::Global<LeakyObject<UnorderedMapProfileDataFromFileInternal>> =
    rt::Global::zeroed();

pub static ENSURE_INIT_PROFILE_DATA_DATA_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ENSURE_INIT_PROFILE_DATA_INITIALIZED: rt::Global<bool> = rt::Global::new(false);

impl ProfileDataFromFile {
    /// Load basic block profiling data for the builtin with the given name, if
    /// such data exists. The returned vector is indexed by block ID, and its
    /// values are the number of times each block was executed while profiling.
    #[cfg(feature = "builtins")]
    pub unsafe fn try_read(name: *const i8) -> *const Self {
        let data = ensure_init_profile_data();
        let it: __hash_map_const_iterator<HashConstIteratorString_5> = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), name, rt::zeroed!(allocator<i8>));
            UnorderedMapProfileDataFromFileInternal::find_const(data, t.live())
        };
        (if eq_hash_const_iterator::<basic_string<i8>, ProfileDataFromFileInternal>(
            it,
            UnorderedMapProfileDataFromFileInternal::end_const(data),
        ) {
            std::ptr::null::<ProfileDataFromFileInternal>()
        } else {
            &raw const (*it.arrow()).second
        }) as *const Self
    }
}
