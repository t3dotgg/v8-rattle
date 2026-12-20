// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/profile-data-reader.cc, src/builtins/profile-data-reader.h

use crate::lib::map::{MapBoolUsizePair, __map_const_iterator, ne_tree_const_iterator};
use crate::lib::string::string;
use crate::lib::tree::{TreeConstIteratorUsizePairBool, TreeNodeBoolUsizePair};
use crate::lib::unordered_map::UnorderedMapUsizeUsize;
use crate::lib::utility::{make_pair, pair};
use crate::src::common::globals::BranchHint;
#[cfg(feature = "builtins")]
use crate::lib::hash_table::HashNodeProfileDataFromFileInternal;
#[cfg(feature = "builtins")]
use crate::lib::unordered_map::UnorderedMapProfileDataFromFileInternal;
#[cfg(not(feature = "libv8.so"))]
use crate::copies::lib::istream::{getline, getline_with_dlm, istream};
#[cfg(not(feature = "libv8.so"))]
use crate::imports::{__errno_location, strtol, strtoul};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::Destroy;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::fstream::ifstream;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::hash_table::__hash_iterator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::ios::{ios, ios_base};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::allocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::eq_str;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::unordered_map::{__hash_map_iterator, eq, eq_hash_const_iterator};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::Construct;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::lazy_instance::LeakyObject;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{check, check_eq, check_implies, check_with_msg, cmp_lt_impl_lhs, v8_fatal};
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::sstream::istringstream;
#[cfg(not(feature = "libv8.so"))]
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
        MapBoolUsizePair::destroy_2::<allocator<TreeNodeBoolUsizePair>>(&raw mut (*this).block_hints_by_id);
    }

    /// A hash of the function's Graph before scheduling. Allows us to avoid using
    /// profiling data if the function has been changed.
    #[inline]
    pub unsafe fn hash(this: *const Self) -> i32 { (*this).hash }

    /// Returns the hint for a pair of blocks with the given IDs.
    #[inline]
    pub unsafe fn get_hint(this: *const Self, true_block_id: usize, false_block_id: usize) -> BranchHint {
        let it = MapBoolUsizePair::find(
            &raw const (*this).block_hints_by_id,
            &make_pair::<usize, usize>(true_block_id, false_block_id),
        );
        if ne_tree_const_iterator::<pair<usize, usize>, bool, TreeNodeBoolUsizePair>(
            it,
            MapBoolUsizePair::end(&raw const (*this).block_hints_by_id),
        ) {
            return if (*__map_const_iterator::<TreeConstIteratorUsizePairBool>::arrow(&raw const it)).second {
                BranchHint::True
            } else {
                BranchHint::False
            };
        }
        BranchHint::None
    }

    #[inline]
    pub unsafe fn get_executed_count(this: *const Self, block_id: usize) -> usize {
        if UnorderedMapUsizeUsize::count(&raw const (*this).executed_count, &raw const block_id) == 0 {
            return 0;
        }
        *UnorderedMapUsizeUsize::at(&raw const (*this).executed_count, &raw const block_id)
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

#[cfg(not(feature = "libv8.so"))]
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
rt::forward!(ProfileDataFromFileInternal as Construct: construct(this: *mut Self) = Self::construct);
#[cfg(feature = "builtins")]
rt::forward!(ProfileDataFromFileInternal as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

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
        let _cmp = cmp_lt_impl_lhs::<usize>(hint, 2);
        rt::check!(_cmp, v8_fatal, c"hint < 2");
        MapBoolUsizePair::insert_pair(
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
        UnorderedMapUsizeUsize::emplace::<*mut usize, *mut usize, *mut usize, *mut usize, usize, usize>(
            &raw mut (*this).base.executed_count,
            &raw mut block_id,
            &raw mut executed_count,
        );
    }
}

#[cfg(feature = "builtins")]
pub unsafe fn ensure_init_profile_data() -> *const UnorderedMapProfileDataFromFileInternal {
    if ENSURE_INIT_PROFILE_DATA_DATA_GUARD.begin() {
        LeakyObject::<UnorderedMapProfileDataFromFileInternal>::construct_3(ENSURE_INIT_PROFILE_DATA_DATA.p());
        ENSURE_INIT_PROFILE_DATA_DATA_GUARD.end();
    }
    if *ENSURE_INIT_PROFILE_DATA_INITIALIZED.p() {
        return LeakyObject::<UnorderedMapProfileDataFromFileInternal>::get(ENSURE_INIT_PROFILE_DATA_DATA.p());
    }
    *ENSURE_INIT_PROFILE_DATA_INITIALIZED.p() = true;
    let filename = V8_FLAGS.turbo_profiling_input.to_str();
    if filename.is_null() {
        return LeakyObject::<UnorderedMapProfileDataFromFileInternal>::get(ENSURE_INIT_PROFILE_DATA_DATA.p());
    }
    rt::object!(file = ifstream::construct_with_s(filename, ios_base::IN));
    check_with_msg!(ios::good(rt::virtual_base_const::<ifstream, ios>(file, -3)), c"Can't read log file");
    {
        rt::scoped!(string, line = string::new());
        while ios::to_bool(rt::virtual_base_const::<istream, ios>(getline(file as *mut istream, &raw mut line), -3)) {
            rt::scoped!(string, token = string::new());
            rt::object!(line_stream = istringstream::construct_copy(&raw const line, ios_base::IN));
            if ios::not(rt::virtual_base_const::<istream, ios>(
                getline_with_dlm(line_stream as *mut istream, &raw mut token, b',' as i8),
                -3,
            )) {
                continue;
            }
            if eq_str(&raw const token, BLOCK_HINT_MARKER.p() as *const i8) {
                // Any line starting with BLOCK_HINT_MARKER is a basic block branch hint.
                // The format is:
                //   literal BLOCK_HINT_MARKER , builtin_name , true_id , false_id , hint
                rt::scoped!(string, builtin_name = string::new());
                rt::check!(
                    !ios::not(rt::virtual_base_const::<istream, ios>(
                        getline_with_dlm(line_stream as *mut istream, &raw mut builtin_name, b',' as i8),
                        -3
                    )),
                    v8_fatal,
                    c"std::getline(line_stream, builtin_name, ',')"
                );
                rt::check!(
                    !ios::not(rt::virtual_base_const::<istream, ios>(
                        getline_with_dlm(line_stream as *mut istream, &raw mut token, b',' as i8),
                        -3
                    )),
                    v8_fatal,
                    c"std::getline(line_stream, token, ',')"
                );
                let mut end: *mut i8 = std::ptr::null_mut::<i8>();
                *__errno_location() = 0;
                let true_id = strtoul(string::c_str(&raw const token), &raw mut end, 0) as u32;
                check!(
                    *__errno_location() == 0 && end as *const i8 != string::c_str(&raw const token),
                    c"errno == 0 && end != token.c_str()"
                );
                rt::check!(
                    !ios::not(rt::virtual_base_const::<istream, ios>(
                        getline_with_dlm(line_stream as *mut istream, &raw mut token, b',' as i8),
                        -3
                    )),
                    v8_fatal,
                    c"std::getline(line_stream, token, ',')"
                );
                let false_id = strtoul(string::c_str(&raw const token), &raw mut end, 0) as u32;
                check!(
                    *__errno_location() == 0 && end as *const i8 != string::c_str(&raw const token),
                    c"errno == 0 && end != token.c_str()"
                );
                getline_with_dlm(line_stream as *mut istream, &raw mut token, b',' as i8);
                check!(ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)), c"line_stream.eof()");
                let hint = strtoul(string::c_str(&raw const token), &raw mut end, 10);
                check!(
                    *__errno_location() == 0 && end as *const i8 != string::c_str(&raw const token),
                    c"errno == 0 && end != token.c_str()"
                );
                let hints_and_hash = UnorderedMapProfileDataFromFileInternal::index_copy(
                    LeakyObject::<UnorderedMapProfileDataFromFileInternal>::get(ENSURE_INIT_PROFILE_DATA_DATA.p()),
                    &raw const builtin_name,
                );
                // Only the first hint for each branch will be used.
                ProfileDataFromFileInternal::add_hint_to_block(
                    hints_and_hash,
                    true_id as usize,
                    false_id as usize,
                    hint,
                );
                check!(ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)), c"line_stream.eof()");
            } else if eq_str(&raw const token, BLOCK_COUNTER_MARKER.p() as *const i8) {
                // Any line starting with BLOCK_COUNTER_MARKER is a basic block execution
                // count. The format is:
                //   literal BLOCK_COUNTER_MARKER , builtin_name , block_id , count
                rt::scoped!(string, builtin_name = string::new());
                rt::check!(
                    !ios::not(rt::virtual_base_const::<istream, ios>(
                        getline_with_dlm(line_stream as *mut istream, &raw mut builtin_name, b',' as i8),
                        -3
                    )),
                    v8_fatal,
                    c"std::getline(line_stream, builtin_name, ',')"
                );
                rt::scoped!(string, block_id_str = string::new());
                rt::check!(
                    !ios::not(rt::virtual_base_const::<istream, ios>(
                        getline_with_dlm(line_stream as *mut istream, &raw mut block_id_str, b',' as i8),
                        -3
                    )),
                    v8_fatal,
                    c"std::getline(line_stream, block_id_str, ',')"
                );
                let mut end: *mut i8 = std::ptr::null_mut::<i8>();
                *__errno_location() = 0;
                let block_id = strtoul(string::c_str(&raw const block_id_str), &raw mut end, 10) as u32;
                check_eq!(*__errno_location(), 0, c"(*__errno_location ()) == 0");
                rt::scoped!(string, executed_count_str = string::new());
                rt::check!(
                    !ios::not(rt::virtual_base_const::<istream, ios>(
                        getline_with_dlm(line_stream as *mut istream, &raw mut executed_count_str, b',' as i8),
                        -3
                    )),
                    v8_fatal,
                    c"std::getline(line_stream, executed_count_str, ',')"
                );
                let executed_count = strtoul(string::c_str(&raw const executed_count_str), &raw mut end, 10);
                check!(
                    *__errno_location() == 0 && end as *const i8 != string::c_str(&raw const executed_count_str),
                    c"errno == 0 && end != executed_count_str.c_str()"
                );
                let block_count = UnorderedMapProfileDataFromFileInternal::index_copy(
                    LeakyObject::<UnorderedMapProfileDataFromFileInternal>::get(ENSURE_INIT_PROFILE_DATA_DATA.p()),
                    &raw const builtin_name,
                );
                ProfileDataFromFileInternal::add_block_execution_count(block_count, block_id as usize, executed_count);
                check!(ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)), c"line_stream.eof()");
            } else if eq_str(&raw const token, BUILTIN_HASH_MARKER.p() as *const i8) {
                // Any line starting with BUILTIN_HASH_MARKER is a function hash record.
                // As defined by V8FileLogger::BuiltinHashEvent, the format is:
                //   literal BUILTIN_HASH_MARKER , builtin_name , hash
                rt::scoped!(string, builtin_name = string::new());
                rt::check!(
                    !ios::not(rt::virtual_base_const::<istream, ios>(
                        getline_with_dlm(line_stream as *mut istream, &raw mut builtin_name, b',' as i8),
                        -3
                    )),
                    v8_fatal,
                    c"std::getline(line_stream, builtin_name, ',')"
                );
                getline_with_dlm(line_stream as *mut istream, &raw mut token, b',' as i8);
                check!(ios::eof(rt::virtual_base_const::<istringstream, ios>(line_stream, -3)), c"line_stream.eof()");
                let mut end: *mut i8 = std::ptr::null_mut::<i8>();
                let hash = strtol(string::c_str(&raw const token), &raw mut end, 0) as i32;
                check!(
                    *__errno_location() == 0 && end as *const i8 != string::c_str(&raw const token),
                    c"errno == 0 && end != token.c_str()"
                );
                let hints_and_hash = UnorderedMapProfileDataFromFileInternal::index_copy(
                    LeakyObject::<UnorderedMapProfileDataFromFileInternal>::get(ENSURE_INIT_PROFILE_DATA_DATA.p()),
                    &raw const builtin_name,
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
    let mut begin = UnorderedMapProfileDataFromFileInternal::begin_mut(range);
    let mut end = UnorderedMapProfileDataFromFileInternal::end_mut(range);
    while !eq::<string, ProfileDataFromFileInternal>(begin, end) {
        let pair = begin.deref() as *const pair<string, ProfileDataFromFileInternal>;
        // Every function is required to have a hash in the log.
        check!(ProfileDataFromFileInternal::hash_has_value(&raw const (*pair).second), c"pair.second.hash_has_value()");
        __hash_map_iterator::<__hash_iterator<*mut HashNodeProfileDataFromFileInternal>>::inc(&raw mut begin);
    }
    LeakyObject::<UnorderedMapProfileDataFromFileInternal>::get(ENSURE_INIT_PROFILE_DATA_DATA.p())
}

#[cfg(feature = "builtins")]
pub static ENSURE_INIT_PROFILE_DATA_DATA: rt::Global<LeakyObject<UnorderedMapProfileDataFromFileInternal>> =
    rt::Global::zeroed();

pub static ENSURE_INIT_PROFILE_DATA_DATA_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ENSURE_INIT_PROFILE_DATA_INITIALIZED: rt::Global<bool> = rt::Global::new(false);

#[cfg(not(feature = "libv8.so"))]
impl ProfileDataFromFile {
    /// Load basic block profiling data for the builtin with the given name, if
    /// such data exists. The returned vector is indexed by block ID, and its
    /// values are the number of times each block was executed while profiling.
    #[cfg(feature = "builtins")]
    pub unsafe fn try_read(name: *const i8) -> *const Self {
        let data = ensure_init_profile_data();
        let it = UnorderedMapProfileDataFromFileInternal::find(
            data,
            &rt::scoped(string::with_s(name, rt::zeroed!(allocator<i8>))).0,
        );
        (if eq_hash_const_iterator::<string, ProfileDataFromFileInternal>(
            it,
            UnorderedMapProfileDataFromFileInternal::end(data),
        ) {
            std::ptr::null::<ProfileDataFromFileInternal>()
        } else {
            &raw const (*it.arrow()).second
        }) as *const Self
    }
}
