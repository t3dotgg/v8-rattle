// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/domains/in_regexp_impl.cc, third_party/fuzztest/src/fuzztest/internal/domains/in_regexp_impl.h

use crate::imports::{construct_with_file_and_failure_msg, str_cat_with_alpha_num};
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{bernoulli, uniform_bit_gen_ref, uniform_bit_gen_ref_u32};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalRegexpDFAEdge};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorI32Optional, VectorI32Vector, vector};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBaseInRegexpImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{RegexpDFA, RegexpDFAEdge};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::StringPrinter;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRegexpImpl {
    pub base: DomainBaseInRegexpImpl,
    pub regex_str: string,
    pub dfa: RegexpDFA,
}

rt::derives!(InRegexpImpl, base: DomainBaseInRegexpImpl);

impl InRegexpImpl {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base: DomainBaseInRegexpImpl::new_copy(other.cast()),
            regex_str: string::new_copy(other.regex_str.p()),
            dfa: RegexpDFA::new_copy(other.dfa.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.dfa.destroy();
        self.regex_str.destroy();
        DomainBaseInRegexpImpl::destroy(self);
    }

    pub unsafe fn construct(&self, regex_str: string_view) {
        *self.p().cast::<DomainBaseInRegexpImpl>().m() = DomainBaseInRegexpImpl::new_2();
        self.m().regex_str = string::with_string_view(regex_str, rt::zeroed!(allocator<i8>));
        RegexpDFA::create(self.dfa.p(), self.regex_str.to_basic_string_view());
    }

    pub unsafe fn init(&self, ret: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>, prng: BitGenRef) {
        {
            rt::object!(OptionalRegexpDFAEdge, mut seed = self.maybe_get_random_seed_bit_gen_ref_6(prng));
            if seed.to_bool() {
                *ret.m() = vector::new_copy(seed.deref_mut());
                return;
            }
        }
        rt::local!(path, StatusOr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>);
        {
            rt::object!(string, t = self.dfa.generate_string(prng));
            self.dfa.string_to_path(path, t.to_basic_string_view());
        }
        let _path = rt::guard(path);
        if !path.ok() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_regexp_impl.cc".as_ptr(),
                48,
                c"path.ok()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<33>(Ptr::new(rt::literal(b"Init should generate valid paths\0"))),
            );
        }
        *ret.m() = vector::new_copy(
            (*path.cast::<OperatorBase<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>>()).deref_mut(),
        );
    }

    /// Strategy: Parse the input string into a path in the DFA. Pick a node in the
    /// path and random walk from the node until we reach an end state or go back
    /// to the original path.
    pub unsafe fn mutate(
        &self,
        path: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
        mut prng: BitGenRef,
        p3: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        if only_shrink {
            // Fast path to remove loop.
            if bernoulli(prng.p(), 0.5) {
                if self.shrink_by_remove_loop(prng, path) {
                    return;
                }
            }
            if self.shrink_by_find_shorter_sub_path(prng, path) {
                return;
            }
            return;
        }
        let rand_offset = uniform_bit_gen_ref_u32(prng.p(), 0, path.size());
        // Maps states to the path index of their first appearance. We want the
        // mutation to be minimal, so if a state appears multiple times in the path,
        // we only keep the index of its first appearance.
        rt::scoped!(
            VectorI32Optional,
            sink_states_first_appearance = VectorI32Optional::with_n(self.dfa.state_count())
        );
        let mut i = rand_offset;
        while i < path.size() {
            'next: {
                let state_id = path.index_mut(i).from_state_id;
                if sink_states_first_appearance.index_mut(state_id as usize).has_value() {
                    break 'next;
                }
                sink_states_first_appearance.index_mut(state_id as usize).assign_value(i);
            }
            i = i.wrapping_add(1);
        }
        rt::object!(vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, new_subpath = self.dfa.find_path(path.index_mut(rand_offset).from_state_id, sink_states_first_appearance.p(), prng));
        let to_state_id = new_subpath.back_mut().from_state_id;
        new_subpath.pop_back();
        rt::scoped!(vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, new_path = vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::new());
        for i in 0..rand_offset {
            new_path.push_back_copy(*path.index_mut(i));
        }
        let mut i: usize = 0;
        while i < new_subpath.size() {
            new_path.push_back_copy(*new_subpath.index_mut(i));
            i += 1;
        }
        // Found a node in the original path, so we append the remaining substring
        // of the original path.
        if sink_states_first_appearance.index_mut(to_state_id as usize).has_value() {
            let mut i = *(*sink_states_first_appearance.index_mut(to_state_id as usize)).deref_mut() as usize;
            while i < path.size() {
                new_path.push_back_copy(*path.index_mut(i));
                i += 1;
            }
        }
        self.validate_path_roundtrip(new_path.p());
        path.assign_move(new_path.p());
    }

    pub unsafe fn get_printer(&self) -> StringPrinter { StringPrinter { _empty: 0 } }

    pub unsafe fn get_value(&self, ret: Ptr<string>, v: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>) {
        rt::object!(StatusOr<string>, val = self.dfa.path_to_string(v));
        if !val.ok() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_regexp_impl.cc".as_ptr(),
                105,
                c"val.ok()".as_ptr(),
            );
            rt::zeroed!(Voidify)
                .and(t.live().internal_stream().shl_i8::<19>(Ptr::new(rt::literal(b"Corpus is invalid!\0"))));
        }
        *ret.m() = string::new_copy((*val.cast::<OperatorBase<string>>()).deref_mut());
    }

    pub unsafe fn from_value(&self, ret: Ptr<OptionalRegexpDFAEdge>, v: Ptr<string>) {
        rt::object!(
            StatusOr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
            path = self.dfa.string_to_path(v.to_basic_string_view())
        );
        if !path.ok() {
            *ret.m() = OptionalRegexpDFAEdge::from_nullopt_t(NULLOPT);
            return;
        }
        *ret.m() = OptionalRegexpDFAEdge::from_value_3(
            (*path.cast::<OperatorBase<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>>()).deref_mut(),
        );
    }

    pub unsafe fn parse_corpus(&self, ret: Ptr<OptionalRegexpDFAEdge>, obj: Ptr<IRObject>) {
        let subs = obj.subs();
        if !subs.to_bool_2() {
            *ret.m() = OptionalRegexpDFAEdge::from_nullopt_t(NULLOPT);
            return;
        }
        if subs.arrow_mut_2().size() % 2 != 0 {
            *ret.m() = OptionalRegexpDFAEdge::from_nullopt_t(NULLOPT);
            return;
        }
        rt::scoped!(vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, corpus_value = vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::new());
        let mut i: usize = 0;
        while i < subs.arrow_mut_2().size() {
            let from_state_id = subs.deref_mut().index(i).to_corpus_i32();
            let edge_index = subs.deref_mut().index(i + 1).to_corpus_i32();
            if !from_state_id.has_value() || !edge_index.has_value() {
                *ret.m() = OptionalRegexpDFAEdge::from_nullopt_t(NULLOPT);
                return;
            }
            corpus_value.push_back_move(RegexpDFAEdge {
                from_state_id: *from_state_id.deref_mut(),
                edge_index: *edge_index.deref_mut(),
            });
            i = i.wrapping_add(2);
        }
        *ret.m() = OptionalRegexpDFAEdge::from_value(corpus_value.p());
    }

    pub unsafe fn serialize_corpus(
        &self,
        ret: Ptr<IRObject>,
        path: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
    ) {
        *ret.m() = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = ret.mutable_subs();
        for edge in rt::each(path.begin().__i, path.end().__i) {
            {
                rt::object!(IRObject, t = IRObject::from_corpus::<i32>(edge.from_state_id));
                subs.push_back_move_2(t);
            }
            rt::object!(IRObject, t = IRObject::from_corpus::<i32>(edge.edge_index));
            subs.push_back_move_2(t);
        }
        core::mem::forget(_obj);
    }

    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
    ) {
        // Check whether this is a valid path in the DFA.
        rt::object!(StatusOr<string>, str_ = self.dfa.path_to_string(corpus_value));
        if str_.ok() {
            ok_status(ret);
            return;
        }
        let mut t = rt::room!(AlphaNum);
        let mut t_2 = rt::room!(AlphaNum);
        let mut t_3 = rt::room!(AlphaNum);
        rt::temp!(t_4, string);
        prefix(
            ret,
            str_.status(),
            ({
                t = AlphaNum::new(c"Invalid value for InRegexp(\"".p());
                t_2 = AlphaNum::from_string(self.regex_str.p());
                t_3 = AlphaNum::new(c"\")".p());
                str_cat_with_alpha_num(t_4.p().raw(), t.p().raw(), t_2.p().raw(), t_3.p().raw());
                t_4.live()
            })
            .to_basic_string_view(),
        );
    }

    pub unsafe fn validate_path_roundtrip(&self, path: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>) {
        rt::object!(StatusOr<string>, str_ = self.dfa.path_to_string(path));
        if !str_.ok() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_regexp_impl.cc".as_ptr(),
                153,
                c"str.ok()".as_ptr(),
            );
            rt::zeroed!(Voidify)
                .and(t.live().internal_stream().shl_i8::<25>(Ptr::new(rt::literal(b"Invalid path in the DFA!\0"))));
        }
        rt::object!(
            StatusOr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
            new_path =
                self.dfa.string_to_path((*str_.cast::<OperatorBase<string>>()).deref_mut().to_basic_string_view())
        );
        if !new_path.ok() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_regexp_impl.cc".as_ptr(),
                155,
                c"new_path.ok()".as_ptr(),
            );
            rt::zeroed!(Voidify)
                .and(t.live().internal_stream().shl_i8::<25>(Ptr::new(rt::literal(b"Invalid path in the DFA!\0"))));
        }
    }

    /// Remove a random loop in the DFA path and return the string from the
    /// modified path. A loop is a subpath that starts and ends with the same
    /// state.
    pub unsafe fn shrink_by_remove_loop(
        &self,
        mut prng: BitGenRef,
        path: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
    ) -> bool {
        rt::scoped!(VectorI32Vector, state_appearances = VectorI32Vector::with_n(self.dfa.state_count()));
        let mut i: i32 = 0;
        while (i as usize) < path.size() {
            state_appearances.index_mut(path.index_mut(i as usize).from_state_id as usize).push_back_copy(i);
            i = i.wrapping_add(1);
        }
        rt::scoped!(vector<i32, allocator<i32>>, states_with_loop = vector::<i32, allocator<i32>>::new());
        let mut i: i32 = 0;
        while (i as usize) < self.dfa.state_count() {
            if state_appearances.index_mut(i as usize).size() > 1 {
                states_with_loop.push_back_copy(i);
            }
            i = i.wrapping_add(1);
        }
        if !states_with_loop.empty() {
            let rand_state_id =
                *states_with_loop.index_mut(uniform_bit_gen_ref_u32(prng.p(), 0, states_with_loop.size())) as usize;
            let loop_indexes = state_appearances.index_mut(rand_state_id);
            let loop_start = uniform_bit_gen_ref_u32(prng.p(), 0, loop_indexes.size().wrapping_sub(1));
            let loop_end = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(
                prng.p(),
                loop_start.wrapping_add(1),
                loop_indexes.size(),
            );
            // Delete the detected loop.
            path.erase_wrap_iter(
                __wrap_iter::from_ptr(path.begin_mut().add(*loop_indexes.index_mut(loop_start) as isize)),
                __wrap_iter::from_ptr(path.begin_mut().add(*loop_indexes.index_mut(loop_end) as isize)),
            );
            self.validate_path_roundtrip(path);
            return true;
        }
        false
    }

    /// Randomly pick a subpath and try to replace it with a shorter one. As this
    /// might fail we keep trying until success or the maximum number of trials is
    /// reached.
    pub unsafe fn shrink_by_find_shorter_sub_path(
        &self,
        mut prng: BitGenRef,
        path: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
    ) -> bool {
        if path.size() <= 1 {
            return false;
        }
        let n_trial: i32 = 40;
        let max_exploration_length: i32 = 100;
        for i in 0..n_trial {
            // Pick any state in `path` as the start of the subpath, *except* the one
            // in the last element.
            let from_index = uniform_bit_gen_ref_u32(prng.p(), 0, path.size().wrapping_sub(1));
            let from_state_id = path.index_mut(from_index).from_state_id;
            // Pick a state after the "from state" as the end of the subpath.
            let to_index: usize;
            let length: usize;
            let to_state_id: i32;
            if i <= 40 / 2 {
                // Pick any state in `path` after the "from state" as the end of the
                // subpath; this excludes the "end state".
                to_index = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(
                    prng.p(),
                    from_index.wrapping_add(1),
                    from_index.wrapping_add(max_exploration_length as usize).min(path.size()),
                );
                to_state_id = path.index_mut(to_index).from_state_id;
                length = to_index.wrapping_sub(from_index);
            } else {
                // If failing too many times, try to find a shorter path to the
                // end_state as a fall back. In this case, to_index isn't the index of
                // a valid element in `path`.
                to_index = path.size();
                to_state_id = self.dfa.end_state_id();
                length = to_index.wrapping_sub(from_index);
            }
            if length == 1 {
                continue;
            }
            rt::object!(vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, new_subpath = self.dfa.find_path_within_length_dfs(from_state_id, to_state_id, length as i32, prng));
            // If the size is unchanged, keep trying.
            if new_subpath.size() == length {
                continue;
            }
            rt::scoped!(vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, new_path = vector::with_first_first_wrap_iter(path.begin_mut(), path.begin_mut().add(from_index as isize)));
            new_path.insert_copy_with_last(
                __wrap_iter::from_ptr(new_path.end_mut()),
                new_subpath.begin_mut(),
                new_subpath.end_mut(),
            );
            let mut idx = to_index;
            while idx < path.size() {
                new_path.push_back_copy(*path.index_mut(idx));
                idx += 1;
            }
            self.validate_path_roundtrip(new_path.p());
            path.assign_move(new_path.p());
            return true;
        }
        false
    }
}
