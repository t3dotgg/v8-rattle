// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/profile-data-reader.cc, src/builtins/profile-data-reader.h

use crate::lib::map::{MapBoolUsizePair, ne_tree_const_iterator};
use crate::lib::string::string;
use crate::lib::unordered_map::UnorderedMapUsizeUsize;
use crate::lib::utility::{make_pair, pair};
use crate::src::common::globals::BranchHint;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "builtins")]
use crate::lib::unordered_map::UnorderedMapProfileDataFromFileInternal;
#[cfg(not(feature = "libv8.so"))]
use crate::copies::lib::istream::{getline, getline_with_dlm, istream};
#[cfg(not(feature = "libv8.so"))]
use crate::imports::{__errno_location, strtol, strtoul};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::fstream::ifstream;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::ios::{ios, ios_base};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::allocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::eq_str;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tree::TreeNodeBoolUsizePair;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::unordered_map::{eq, eq_hash_const_iterator};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::lazy_instance::LeakyObject;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{check, check_eq, check_implies, check_with_msg, cmp_lt_impl, v8_fatal};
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
    pub unsafe fn construct(&self) {
        self.m().hash = 0;
        self.block_hints_by_id.construct();
        self.m().executed_count = UnorderedMapUsizeUsize::new();
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn destroy(&self) {
        self.executed_count.destroy_2();
        self.block_hints_by_id.destroy_3::<allocator<TreeNodeBoolUsizePair>>();
    }

    /// A hash of the function's Graph before scheduling. Allows us to avoid using
    /// profiling data if the function has been changed.
    #[inline]
    pub unsafe fn hash(&self) -> i32 { self.hash }

    /// Returns the hint for a pair of blocks with the given IDs.
    #[inline]
    pub unsafe fn get_hint(&self, true_block_id: usize, false_block_id: usize) -> BranchHint {
        let it = self
            .block_hints_by_id
            .find(Ptr::to(&mut make_pair::<Ptr<usize>, Ptr<usize>, _, _, usize, usize>(true_block_id, false_block_id)));
        if ne_tree_const_iterator(it, self.block_hints_by_id.end()) {
            return if it.second { BranchHint::True } else { BranchHint::False };
        }
        BranchHint::None
    }

    #[inline]
    pub unsafe fn get_executed_count(&self, block_id: usize) -> usize {
        if self.executed_count.count(block_id.p()) == 0 {
            return 0;
        }
        *self.executed_count.at_2(block_id.p())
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

rt::derives!(ProfileDataFromFileInternal, base: ProfileDataFromFile);

impl ProfileDataFromFileInternal {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn construct(&self) {
        ProfileDataFromFile::construct(self);
        self.m().hash_has_value = false;
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn destroy(&self) { ProfileDataFromFile::destroy(self); }

    #[inline]
    pub unsafe fn hash_has_value(&self) -> bool { self.hash_has_value }

    #[inline]
    pub unsafe fn set_hash(&self, hash: i32) {
        self.m().hash = hash;
        self.m().hash_has_value = true;
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn add_hint_to_block(&self, true_block_id: usize, false_block_id: usize, hint: usize) {
        let _cmp = cmp_lt_impl(hint, 2);
        rt::check!(_cmp, v8_fatal, c"hint < 2");
        self.block_hints_by_id.insert_pair(Ptr::to(&mut make_pair::<
            pair<usize, usize>,
            bool,
            _,
            _,
            pair<usize, usize>,
            bool,
        >(
            make_pair::<Ptr<usize>, Ptr<usize>, _, _, usize, usize>(true_block_id, false_block_id),
            hint != 0,
        )));
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn add_block_execution_count(&self, mut block_id: usize, mut executed_count: usize) {
        self.executed_count.emplace::<Ptr<usize>, Ptr<usize>, usize>(block_id.p(), executed_count.p());
    }
}

#[cfg(feature = "builtins")]
pub unsafe fn ensure_init_profile_data() -> Ptr<UnorderedMapProfileDataFromFileInternal> {
    if ENSURE_INIT_PROFILE_DATA_DATA_GUARD.begin() {
        ENSURE_INIT_PROFILE_DATA_DATA.p().construct();
        ENSURE_INIT_PROFILE_DATA_DATA_GUARD.end();
    }
    if *ENSURE_INIT_PROFILE_DATA_INITIALIZED.p() {
        return ENSURE_INIT_PROFILE_DATA_DATA.p().get();
    }
    *ENSURE_INIT_PROFILE_DATA_INITIALIZED.p().m() = true;
    let filename = V8_FLAGS.turbo_profiling_input.to_value();
    if filename.is_null() {
        return ENSURE_INIT_PROFILE_DATA_DATA.p().get();
    }
    rt::object!(file = ifstream::construct_with_value(filename, ios_base::IN));
    check_with_msg!(rt::virtual_base::<ifstream, ios>(file, -3).good(), c"Can't read log file");
    {
        rt::scoped!(string, line = string::new());
        while rt::virtual_base::<istream, ios>(getline(file.cast(), line.p()), -3).to_bool() {
            rt::scoped!(string, token = string::new());
            rt::object!(line_stream = istringstream::construct_copy(line.p(), ios_base::IN));
            if rt::virtual_base::<istream, ios>(getline_with_dlm(line_stream.cast(), token.p(), b',' as i8), -3).not() {
                continue;
            }
            if eq_str(token.p(), BLOCK_HINT_MARKER.p().cast()) {
                // Any line starting with BLOCK_HINT_MARKER is a basic block branch hint.
                // The format is:
                //   literal BLOCK_HINT_MARKER , builtin_name , true_id , false_id , hint
                rt::scoped!(string, builtin_name = string::new());
                rt::check!(
                    !rt::virtual_base::<istream, ios>(
                        getline_with_dlm(line_stream.cast(), builtin_name.p(), b',' as i8),
                        -3
                    )
                    .not(),
                    v8_fatal,
                    c"std::getline(line_stream, builtin_name, ',')"
                );
                rt::check!(
                    !rt::virtual_base::<istream, ios>(getline_with_dlm(line_stream.cast(), token.p(), b',' as i8), -3)
                        .not(),
                    v8_fatal,
                    c"std::getline(line_stream, token, ',')"
                );
                let mut end: Ptr<i8> = Ptr::null();
                *__errno_location() = 0;
                let true_id = strtoul(token.c_str().raw(), end.p().raw(), 0) as u32;
                check!(*__errno_location() == 0 && end != token.c_str(), c"errno == 0 && end != token.c_str()");
                rt::check!(
                    !rt::virtual_base::<istream, ios>(getline_with_dlm(line_stream.cast(), token.p(), b',' as i8), -3)
                        .not(),
                    v8_fatal,
                    c"std::getline(line_stream, token, ',')"
                );
                let false_id = strtoul(token.c_str().raw(), end.p().raw(), 0) as u32;
                check!(*__errno_location() == 0 && end != token.c_str(), c"errno == 0 && end != token.c_str()");
                getline_with_dlm(line_stream.cast(), token.p(), b',' as i8);
                check!(rt::virtual_base::<istringstream, ios>(line_stream, -3).eof(), c"line_stream.eof()");
                let hint = strtoul(token.c_str().raw(), end.p().raw(), 10);
                check!(*__errno_location() == 0 && end != token.c_str(), c"errno == 0 && end != token.c_str()");
                let hints_and_hash = ENSURE_INIT_PROFILE_DATA_DATA.p().get().index_copy_5(builtin_name.p());
                // Only the first hint for each branch will be used.
                hints_and_hash.add_hint_to_block(true_id as usize, false_id as usize, hint);
                check!(rt::virtual_base::<istringstream, ios>(line_stream, -3).eof(), c"line_stream.eof()");
            } else if eq_str(token.p(), BLOCK_COUNTER_MARKER.p().cast()) {
                // Any line starting with BLOCK_COUNTER_MARKER is a basic block execution
                // count. The format is:
                //   literal BLOCK_COUNTER_MARKER , builtin_name , block_id , count
                rt::scoped!(string, builtin_name = string::new());
                rt::check!(
                    !rt::virtual_base::<istream, ios>(
                        getline_with_dlm(line_stream.cast(), builtin_name.p(), b',' as i8),
                        -3
                    )
                    .not(),
                    v8_fatal,
                    c"std::getline(line_stream, builtin_name, ',')"
                );
                rt::scoped!(string, block_id_str = string::new());
                rt::check!(
                    !rt::virtual_base::<istream, ios>(
                        getline_with_dlm(line_stream.cast(), block_id_str.p(), b',' as i8),
                        -3
                    )
                    .not(),
                    v8_fatal,
                    c"std::getline(line_stream, block_id_str, ',')"
                );
                let mut end: Ptr<i8> = Ptr::null();
                *__errno_location() = 0;
                let block_id = strtoul(block_id_str.c_str().raw(), end.p().raw(), 10) as u32;
                check_eq!(*__errno_location(), 0, c"(*__errno_location ()) == 0");
                rt::scoped!(string, executed_count_str = string::new());
                rt::check!(
                    !rt::virtual_base::<istream, ios>(
                        getline_with_dlm(line_stream.cast(), executed_count_str.p(), b',' as i8),
                        -3
                    )
                    .not(),
                    v8_fatal,
                    c"std::getline(line_stream, executed_count_str, ',')"
                );
                let executed_count = strtoul(executed_count_str.c_str().raw(), end.p().raw(), 10);
                check!(
                    *__errno_location() == 0 && end != executed_count_str.c_str(),
                    c"errno == 0 && end != executed_count_str.c_str()"
                );
                let block_count = ENSURE_INIT_PROFILE_DATA_DATA.p().get().index_copy_5(builtin_name.p());
                block_count.add_block_execution_count(block_id as usize, executed_count);
                check!(rt::virtual_base::<istringstream, ios>(line_stream, -3).eof(), c"line_stream.eof()");
            } else if eq_str(token.p(), BUILTIN_HASH_MARKER.p().cast()) {
                // Any line starting with BUILTIN_HASH_MARKER is a function hash record.
                // As defined by V8FileLogger::BuiltinHashEvent, the format is:
                //   literal BUILTIN_HASH_MARKER , builtin_name , hash
                rt::scoped!(string, builtin_name = string::new());
                rt::check!(
                    !rt::virtual_base::<istream, ios>(
                        getline_with_dlm(line_stream.cast(), builtin_name.p(), b',' as i8),
                        -3
                    )
                    .not(),
                    v8_fatal,
                    c"std::getline(line_stream, builtin_name, ',')"
                );
                getline_with_dlm(line_stream.cast(), token.p(), b',' as i8);
                check!(rt::virtual_base::<istringstream, ios>(line_stream, -3).eof(), c"line_stream.eof()");
                let mut end: Ptr<i8> = Ptr::null();
                let hash = strtol(token.c_str().raw(), end.p().raw(), 0) as i32;
                check!(*__errno_location() == 0 && end != token.c_str(), c"errno == 0 && end != token.c_str()");
                let hints_and_hash = ENSURE_INIT_PROFILE_DATA_DATA.p().get().index_copy_5(builtin_name.p());
                // We allow concatenating data from several Isolates, but expect them all
                // to be running the same build. Any file with mismatched hashes for a
                // function is considered ill-formed.
                check_implies!(
                    hints_and_hash.hash_has_value(),
                    hints_and_hash.hash() == hash,
                    c"hints_and_hash.hash_has_value() implies hints_and_hash.hash() == hash"
                );
                hints_and_hash.set_hash(hash);
            }
        }
    }
    let range = ENSURE_INIT_PROFILE_DATA_DATA.p().get();
    let begin = range.begin_mut();
    let mut end = range.end_mut();
    while !eq(begin, end) {
        let pair = begin.deref();
        // Every function is required to have a hash in the log.
        check!(pair.second.hash_has_value(), c"pair.second.hash_has_value()");
        begin.inc();
    }
    ENSURE_INIT_PROFILE_DATA_DATA.p().get()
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
    pub unsafe fn try_read(name: Ptr<i8>) -> Ptr<Self> {
        let data = ensure_init_profile_data();
        let it = data.find_3(Ptr::to(&mut rt::scoped(string::with_value(name, rt::zeroed!(allocator<i8>))).0));
        (if eq_hash_const_iterator(it, data.end()) {
            Ptr::<ProfileDataFromFileInternal>::null()
        } else {
            it.second.p()
        })
        .cast()
    }
}
