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
// From third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc, third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.h

use crate::imports::construct_with_file_and_failure_msg;
use crate::include::v8_maybe::{AssignMove, Destroy, New, NewWithZone};
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::discrete_distribution::discrete_distribution;
use crate::lib::absl::random::distributions::{bernoulli, uniform_bit_gen_ref};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::algorithm::{lower_bound_with_comp, reverse};
use crate::lib::bit_reference::__bit_reference;
use crate::lib::deque::deque;
use crate::lib::functional::{__policy_storage, function_5};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, distance_2, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::queue::queue;
use crate::lib::string::{add_str_copy, string};
use crate::lib::string_view::string_view;
use crate::lib::type_traits::CallWithNeedle;
use crate::lib::vector::{VectorI32Optional, VectorI32Vector, VectorLastEdgeAndCounter, vector};
use crate::src::base::lazy_instance::Construct;
use crate::src::baseline::baseline_compiler::Call;
use crate::src::copies::lib::optional::eq_v_i32;
use crate::src::copies::lib::vector::VectorBool;
use crate::test_::unittests::copies::lib::absl::random::internal::fast_uniform_bits::GENERATE_MIN;
use crate::test_::unittests::copies::lib::algorithm::sort_state_transition;
use crate::test_::unittests::copies::lib::optional::ne;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapI32I32, FlatHashMapPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_2;
use crate::third_party::abseil_cpp::absl::status::status::{Status, internal_error, invalid_argument_error};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::re2::src::re2::prog::{Prog, ProgMatchKind};
use crate::third_party::re2::src::re2::regexp::{Regexp, RegexpStatus};

/// Represents the deterministic finite automaton (DFA) of a regular expression.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpDFA {
    pub states: vector<RegexpDFAState, allocator<RegexpDFAState>>,
    pub end_state_id: i32,
}

impl RegexpDFA {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            states: vector::<RegexpDFAState, allocator<RegexpDFAState>>::new_copy_vector_2(&raw const (*other).states),
            end_state_id: (*other).end_state_id,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<RegexpDFAState, allocator<RegexpDFAState>>::destroy_2(&raw mut (*this).states);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpDFAState {
    pub next: vector<StateTransition, allocator<StateTransition>>,
    /// The weight represents the probability of an edge being chosen during
    /// random walk. The larger the weight, the higher chance the edge gets
    /// picked. An edge transitioning to a node that is more likely to reach the
    /// end state has larger weight than that doesn't.
    pub edge_weight_distribution: discrete_distribution,
}

/// The special character `256` (END_OF_STRING) indicates the end of the input
/// string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateTransition {
    pub chars_to_match: vector<i16, allocator<i16>>,
    pub next_state_id: i32,
}

impl rt::Destroy for StateTransition {
    #[inline(always)]
    unsafe fn destroy(this: *mut StateTransition) { StateTransition::destroy(this) }
}

impl RegexpDFAState {
    #[inline]
    pub unsafe fn is_end_state(this: *const Self) -> bool {
        vector::<StateTransition, allocator<StateTransition>>::empty(&raw const (*this).next)
    }
}

impl StateTransition {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            chars_to_match: vector::<i16, allocator<i16>>::new_copy(&raw const (*other).chars_to_match),
            next_state_id: (*other).next_state_id,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            chars_to_match: vector::<i16, allocator<i16>>::new_move(&raw mut (*other).chars_to_match),
            next_state_id: (*other).next_state_id,
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        vector::<i16, allocator<i16>>::assign_move(&raw mut (*this).chars_to_match, &raw mut (*other).chars_to_match);
        (*this).next_state_id = (*other).next_state_id;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::<i16, allocator<i16>>::destroy(&raw mut (*this).chars_to_match); }
}

/// `edge_index` is the index for the outgoing edge in State::next
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpDFAEdge {
    pub from_state_id: i32,
    pub edge_index: i32,
}

impl RegexpDFAState {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            next: vector::<StateTransition, allocator<StateTransition>>::new_copy_vector_2(&raw const (*other).next),
            edge_weight_distribution: discrete_distribution::new_copy(&raw const (*other).edge_weight_distribution),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            next: vector::<StateTransition, allocator<StateTransition>>::new_move(&raw mut (*other).next),
            edge_weight_distribution: discrete_distribution::new_move(&raw mut (*other).edge_weight_distribution),
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).next = vector::<StateTransition, allocator<StateTransition>>::new();
        discrete_distribution::construct(&raw mut (*this).edge_weight_distribution);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        vector::<StateTransition, allocator<StateTransition>>::assign_move_move(
            &raw mut (*this).next,
            &raw mut (*other).next,
        );
        discrete_distribution::assign_move(
            &raw mut (*this).edge_weight_distribution,
            &raw mut (*other).edge_weight_distribution,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        discrete_distribution::destroy(&raw mut (*this).edge_weight_distribution);
        vector::<StateTransition, allocator<StateTransition>>::destroy_2(&raw mut (*this).next);
    }
}

impl RegexpDFA {
    #[inline]
    pub unsafe fn state_count(this: *const Self) -> usize {
        vector::<RegexpDFAState, allocator<RegexpDFAState>>::size(&raw const (*this).states)
    }

    #[inline]
    pub unsafe fn end_state_id(this: *const Self) -> i32 { (*this).end_state_id }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { states: vector::<RegexpDFAState, allocator<RegexpDFAState>>::new(), end_state_id: 0 }
    }

    /// We need a special character representing "end of string". This is necessary
    /// to make sure that we have exact matches: i.e., that we always reach end
    /// states with the "end of string".
    pub const END_OF_STRING: i16 = 256;
}

impl rt::Destroy for RegexpDFA {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegexpDFA) { RegexpDFA::destroy(this) }
}

rt::forward!(RegexpDFAState as NewWithZone<*const RegexpDFAState, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(RegexpDFAState as NewWithZone<*mut RegexpDFAState, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(RegexpDFAState as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(RegexpDFAState as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(StateTransition as NewWithZone<*const StateTransition, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(StateTransition as NewWithZone<*mut StateTransition, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(StateTransition as AssignMove<*mut StateTransition, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);
rt::forward!(StateTransition as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl RegexpDFA {
    pub unsafe fn create(ret: *mut Self, regexp: string_view) {
        *ret = Self::new();
        let _dfa = rt::guard(ret);
        Self::build_entire_dfa(ret, Self::compile_regexp(regexp));
        Self::compress_states(ret);
        Self::compute_edge_weights(ret);
        core::mem::forget(_dfa);
    }

    pub unsafe fn generate_string(ret: *mut string, this: *mut Self, mut prng: BitGenRef) {
        *ret = string::new();
        let _result = rt::guard(ret);
        let mut state = vector::<RegexpDFAState, allocator<RegexpDFAState>>::front_mut(&raw mut (*this).states);
        while !RegexpDFAState::is_end_state(state) {
            // Pick a random next state by weight.
            let rand_index = discrete_distribution::call::<BitGenRef, { GENERATE_MIN }, { GENERATE_MIN }>(
                &raw mut (*state).edge_weight_distribution,
                &raw mut prng,
            );
            let parts = vector::<StateTransition, allocator<StateTransition>>::index_mut(
                &raw mut (*state).next,
                rand_index as usize,
            ) as *const StateTransition;
            string::insert_str::<__wrap_iter<*const i16>>(
                ret,
                __wrap_iter::<*const i8>::from_ptr(string::end_mut(ret)),
                vector::<i16, allocator<i16>>::begin(&raw const (*parts).chars_to_match),
                vector::<i16, allocator<i16>>::end(&raw const (*parts).chars_to_match),
            );
            state = vector::<RegexpDFAState, allocator<RegexpDFAState>>::index_mut(
                &raw mut (*this).states,
                (*parts).next_state_id as usize,
            );
            if RegexpDFAState::is_end_state(state) {
                {
                    rt::temp!(t, LogMessageFatal);
                    if !(*vector::<i16, allocator<i16>>::back(&raw const (*parts).chars_to_match)
                        == Self::END_OF_STRING)
                    {
                        construct_with_file_and_failure_msg(
                            t.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                            59,
                            c"fragment.back() == kEndOfString".as_ptr(),
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_i8::<59>(
                            LogMessage::internal_stream(t.live() as *mut LogMessage),
                            rt::literal(b"The last character leading to the end state should be EOS!\0"),
                        ));
                    }
                }
                string::pop_back(ret);
                break;
            }
        }
        core::mem::forget(_result);
    }

    /// Randomly walk from the state of `from_state_id` to any state of
    /// `to_state_ids` or an end state.
    pub unsafe fn find_path(
        ret: *mut vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
        this: *mut Self,
        from_state_id: i32,
        to_state_ids: *const VectorI32Optional,
        mut prng: BitGenRef,
    ) {
        *ret = vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::new();
        let _path = rt::guard(ret);
        let mut cur_state_id = from_state_id;
        let mut cur_state = vector::<RegexpDFAState, allocator<RegexpDFAState>>::index_mut(
            &raw mut (*this).states,
            cur_state_id as usize,
        );
        {
            rt::temp!(t, LogMessageFatal);
            if !!RegexpDFAState::is_end_state(cur_state) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    74,
                    c"!cur_state->is_end_state()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<43>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"Cannot start a DFA path from an end state!\0"),
                ));
            }
        }
        loop {
            // Pick a random next state.
            let offset = discrete_distribution::call::<BitGenRef, { GENERATE_MIN }, { GENERATE_MIN }>(
                &raw mut (*cur_state).edge_weight_distribution,
                &raw mut prng,
            );
            vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::push_back_move(
                ret,
                RegexpDFAEdge { from_state_id: cur_state_id, edge_index: offset },
            );
            let parts = vector::<StateTransition, allocator<StateTransition>>::index_mut(
                &raw mut (*cur_state).next,
                offset as usize,
            ) as *const StateTransition;
            cur_state_id = (*parts).next_state_id;
            cur_state = vector::<RegexpDFAState, allocator<RegexpDFAState>>::index_mut(
                &raw mut (*this).states,
                cur_state_id as usize,
            );
            // Reached an end state or found a state in the original path?
            if RegexpDFAState::is_end_state(cur_state)
                || (*VectorI32Optional::index(to_state_ids, cur_state_id as usize)).base.base.base.base.base.has_value()
            {
                vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::push_back_move(
                    ret,
                    RegexpDFAEdge { from_state_id: cur_state_id, edge_index: -1 },
                );
                break;
            }
        }
        core::mem::forget(_path);
    }

    /// Randomly DFS from the state of `from_state_id` to the state of
    /// `to_state_id`, trying to find a path of length less than, if no, equal to
    /// `length`. If we have multiple such paths, randomly pick one of them. Since
    /// this (nearly) fully explores all the paths, there is no big difference in
    /// the efficiency. And we prefer DFS to BFS for better readability.
    pub unsafe fn find_path_within_length_dfs(
        ret: *mut vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
        this: *mut Self,
        from_state_id: i32,
        to_state_id: i32,
        length: i32,
        mut prng: BitGenRef,
    ) {
        // Each state maintains an edge and a counter for each possible length. The
        // edge is the last edge in the path from `from_state` to the state and can
        // be used to reconstruct the path. And the counter is the number of paths
        // to the state, which can be used for reservoir sampling.
        rt::scoped!(
            VectorLastEdgeAndCounter,
            last_edges_and_counters = VectorLastEdgeAndCounter::with_n_and_x_vector(
                vector::<RegexpDFAState, allocator<RegexpDFAState>>::size(&raw const (*this).states),
                &rt::scoped(vector::<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>::with_n(
                    length.wrapping_add(1) as usize
                ))
                .0
            )
        );
        // Randomness for DFS. Instead of always starting to explore from edge index
        // 0, we start with a different random offset for each state.
        rt::scoped!(vector<i32, allocator<i32>>, rand_edge_offsets = vector::<i32, allocator<i32>>::new());
        vector::<i32, allocator<i32>>::reserve(
            &raw mut rand_edge_offsets,
            vector::<RegexpDFAState, allocator<RegexpDFAState>>::size(&raw const (*this).states),
        );
        for state in rt::each(
            vector::<RegexpDFAState, allocator<RegexpDFAState>>::begin_mut(&raw mut (*this).states).__i,
            vector::<RegexpDFAState, allocator<RegexpDFAState>>::end_mut(&raw mut (*this).states).__i,
        ) {
            vector::<i32, allocator<i32>>::push_back_move(
                &raw mut rand_edge_offsets,
                uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(
                    &raw mut prng,
                    0,
                    vector::<StateTransition, allocator<StateTransition>>::size(&raw const (*state).next) as i32,
                ),
            );
        }
        rt::scoped!(vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, stack = vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::from_initializer_list(initializer_list::of(&[RegexpDFAEdge { from_state_id, edge_index: 0 }])));
        loop {
            'next: {
                let RegexpDFAEdge { from_state_id: current_state_id, edge_index } =
                    *vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::back_mut(&raw mut stack);
                if edge_index as usize
                    == vector::<StateTransition, allocator<StateTransition>>::size(
                        &raw const (*vector::<RegexpDFAState, allocator<RegexpDFAState>>::index_mut(
                            &raw mut (*this).states,
                            current_state_id as usize,
                        ))
                        .next,
                    )
                {
                    vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::pop_back(&raw mut stack);
                    break 'next;
                }
                let p =
                    &raw mut (*vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::back_mut(&raw mut stack)).edge_index;
                *p = (*p).wrapping_add(1);
                let current_path_length =
                    vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::size(&raw const stack) as i32;
                let real_edge_index: i32 = rt::rem(
                    edge_index.wrapping_add(*vector::<i32, allocator<i32>>::index_mut(
                        &raw mut rand_edge_offsets,
                        current_state_id as usize,
                    )),
                    vector::<StateTransition, allocator<StateTransition>>::size(
                        &raw const (*vector::<RegexpDFAState, allocator<RegexpDFAState>>::index_mut(
                            &raw mut (*this).states,
                            current_state_id as usize,
                        ))
                        .next,
                    ) as i32,
                );
                let next_state_id = (*vector::<StateTransition, allocator<StateTransition>>::index_mut(
                    &raw mut (*vector::<RegexpDFAState, allocator<RegexpDFAState>>::index_mut(
                        &raw mut (*this).states,
                        current_state_id as usize,
                    ))
                    .next,
                    real_edge_index as usize,
                ))
                .next_state_id;
                let p_2 = &raw mut (*vector::<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>::index_mut(
                    VectorLastEdgeAndCounter::index_mut(&raw mut last_edges_and_counters, next_state_id as usize),
                    current_path_length as usize,
                ))
                .counter;
                *p_2 = (*p_2).wrapping_add(1);
                let n_path_of_current_length = *p_2;
                // Reservoir Sampling.
                if bernoulli(&raw mut prng, 1.0 / n_path_of_current_length as f64) {
                    optional::<RegexpDFAEdge>::assign_v(
                        &raw mut (*vector::<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>::index_mut(
                            VectorLastEdgeAndCounter::index_mut(
                                &raw mut last_edges_and_counters,
                                next_state_id as usize,
                            ),
                            current_path_length as usize,
                        ))
                        .edge,
                        RegexpDFAEdge { from_state_id: current_state_id, edge_index: real_edge_index },
                    );
                }
                if n_path_of_current_length == 1 && current_path_length != length {
                    vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::push_back_move(
                        &raw mut stack,
                        RegexpDFAEdge { from_state_id: next_state_id, edge_index: 0 },
                    );
                }
            }
            if vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::empty(&raw const stack) {
                break;
            }
        }
        rt::scoped!(vector<i32, allocator<i32>>, candidate_lens = vector::<i32, allocator<i32>>::new());
        let mut len: i32 = 1;
        while len <= length {
            if (*vector::<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>::index_mut(
                VectorLastEdgeAndCounter::index_mut(&raw mut last_edges_and_counters, to_state_id as usize),
                len as usize,
            ))
            .edge
            .base
            .base
            .base
            .base
            .base
            .has_value()
            {
                vector::<i32, allocator<i32>>::push_back_copy(&raw mut candidate_lens, len);
            }
            len = len.wrapping_add(1);
        }
        {
            rt::temp!(t, LogMessageFatal);
            if !!vector::<i32, allocator<i32>>::empty(&raw const candidate_lens) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    147,
                    c"!candidate_lens.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<20>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"Cannot find a path!\0"),
                ));
            }
        }
        let mut state_id = to_state_id;
        *ret = vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::new();
        let _result = rt::guard(ret);
        let mut len = *vector::<i32, allocator<i32>>::index_mut(
            &raw mut candidate_lens,
            uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(
                &raw mut prng,
                0,
                vector::<i32, allocator<i32>>::size(&raw const candidate_lens) as i32,
            ) as usize,
        );
        while len > 0 {
            vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::push_back_copy(
                ret,
                *optional::<RegexpDFAEdge>::deref_mut(
                    &raw mut (*vector::<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>::index_mut(
                        VectorLastEdgeAndCounter::index_mut(&raw mut last_edges_and_counters, state_id as usize),
                        len as usize,
                    ))
                    .edge,
                ),
            );
            state_id = (*vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::back_mut(ret)).from_state_id;
            len -= 1;
        }
        {
            rt::temp!(t, LogMessageFatal);
            if !(state_id == from_state_id) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    157,
                    c"state_id == from_state_id".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<35>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"Cannot find a path from from_state\0"),
                ));
            }
        }
        reverse::<__wrap_iter<*mut RegexpDFAEdge>, 0>(
            vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::begin_mut(ret),
            vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::end_mut(ret),
        );
        core::mem::forget(_result);
    }
}

/// Each state maintains an edge and a counter for each possible length. The
/// edge is the last edge in the path from `from_state` to the state and can
/// be used to reconstruct the path. And the counter is the number of paths
/// to the state, which can be used for reservoir sampling.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LastEdgeAndCounter {
    pub edge: optional<RegexpDFAEdge>,
    pub counter: i32,
}

impl LastEdgeAndCounter {
    #[inline]
    pub unsafe fn new() -> Self { Self { edge: optional::<RegexpDFAEdge>::new(), counter: 0 } }
}

rt::forward!(LastEdgeAndCounter as New: new() -> Self = Self::new);

impl RegexpDFA {
    pub unsafe fn string_to_path(
        ret: *mut StatusOr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
        this: *const Self,
        s: string_view,
    ) {
        rt::scoped!(vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, path = vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::new());
        let mut state_id: i32 = 0;
        rt::scoped!(vector<i16, allocator<i16>>, characters = vector::<i16, allocator<i16>>::new());
        vector::<i16, allocator<i16>>::reserve(&raw mut characters, s.size());
        for c in rt::values(s.begin().__i, s.end().__i) {
            vector::<i16, allocator<i16>>::push_back_move(&raw mut characters, c as u8 as i16);
        }
        vector::<i16, allocator<i16>>::push_back_copy(&raw mut characters, Self::END_OF_STRING);
        let mut cur_index: usize = 0;
        while cur_index < vector::<i16, allocator<i16>>::size(&raw const characters) {
            let mut edge_index = Self::next_state(
                this,
                vector::<RegexpDFAState, allocator<RegexpDFAState>>::index(
                    &raw const (*this).states,
                    state_id as usize,
                ),
                &raw const characters,
                &raw mut cur_index,
            );
            if !edge_index.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    internal_error(
                        t.p(),
                        string_view::of(c"Error while matching a string with a DFA."),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            178,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                        ),
                    );
                    <StatusOr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>>::construct_from_status(ret, t.live());
                }
                return;
            }
            vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::push_back_move(
                &raw mut path,
                RegexpDFAEdge { from_state_id: state_id, edge_index: *optional::<i32>::deref_mut(&raw mut edge_index) },
            );
            state_id = (*vector::<StateTransition, allocator<StateTransition>>::index(
                &raw const (*vector::<RegexpDFAState, allocator<RegexpDFAState>>::index(
                    &raw const (*this).states,
                    state_id as usize,
                ))
                .next,
                *optional::<i32>::deref_mut(&raw mut edge_index) as usize,
            ))
            .next_state_id;
        }
        if !RegexpDFAState::is_end_state(vector::<RegexpDFAState, allocator<RegexpDFAState>>::index(
            &raw const (*this).states,
            state_id as usize,
        )) {
            {
                rt::temp!(t, Status);
                invalid_argument_error(
                    t.p(),
                    string_view::of(c"Didn't reach an end state while matching a string with a DFA."),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        184,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    ),
                );
                <StatusOr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>>::construct_from_status(ret, t.live());
            }
            return;
        }
        if cur_index != vector::<i16, allocator<i16>>::size(&raw const characters)
            || vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::empty(&raw const path)
        {
            {
                rt::temp!(t, Status);
                internal_error(
                    t.p(),
                    string_view::of(c"Impossible case while matching a string with a DFA!"),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        188,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    ),
                );
                <StatusOr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>>::construct_from_status(ret, t.live());
            }
            return;
        }
        <StatusOr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>>::construct_from_u(ret, &raw mut path);
    }

    pub unsafe fn path_to_string(
        ret: *mut StatusOr<string>,
        this: *const Self,
        path: *const vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
    ) {
        rt::scoped!(string, result = string::new());
        let mut next_state_id = optional::<i32>::new_2();
        let mut begin = vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::begin(path);
        let end = vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::end(path);
        while !eq_wrap_iter_wrap_iter::<RegexpDFAEdge>(begin, end) {
            let parts = begin.deref();
            if (*parts).from_state_id as usize
                >= vector::<RegexpDFAState, allocator<RegexpDFAState>>::size(&raw const (*this).states)
                || (*parts).edge_index as usize
                    >= vector::<StateTransition, allocator<StateTransition>>::size(
                        &raw const (*vector::<RegexpDFAState, allocator<RegexpDFAState>>::index(
                            &raw const (*this).states,
                            (*parts).from_state_id as usize,
                        ))
                        .next,
                    )
                || (next_state_id.base.base.base.base.base.has_value()
                    && ne(&raw const next_state_id, &raw const (*parts).from_state_id))
            {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Invalid DFA path."),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            202,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                        ),
                    );
                    <StatusOr<string>>::construct_from_status(ret, t.live());
                }
                return;
            }
            let transition = vector::<StateTransition, allocator<StateTransition>>::index(
                &raw const (*vector::<RegexpDFAState, allocator<RegexpDFAState>>::index(
                    &raw const (*this).states,
                    (*parts).from_state_id as usize,
                ))
                .next,
                (*parts).edge_index as usize,
            );
            next_state_id = optional::<i32>::from_v_2((*transition).next_state_id);
            let fragment = &raw const (*transition).chars_to_match;
            string::insert_str::<__wrap_iter<*const i16>>(
                &raw mut result,
                __wrap_iter::<*const i8>::from_ptr(string::end_mut(&raw mut result)),
                vector::<i16, allocator<i16>>::begin(fragment),
                vector::<i16, allocator<i16>>::end(fragment),
            );
            if eq_v_i32(&raw const next_state_id, &raw const (*this).end_state_id) {
                {
                    rt::temp!(t, LogMessageFatal);
                    if !(*vector::<i16, allocator<i16>>::back(fragment) == Self::END_OF_STRING) {
                        construct_with_file_and_failure_msg(
                            t.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                            210,
                            c"fragment.back() == kEndOfString".as_ptr(),
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_i8::<59>(
                            LogMessage::internal_stream(t.live() as *mut LogMessage),
                            rt::literal(b"The last character leading to the end state should be EOS!\0"),
                        ));
                    }
                }
                string::pop_back(&raw mut result);
            }
            __wrap_iter::<*const RegexpDFAEdge>::inc(&raw mut begin);
        }
        if ne(&raw const next_state_id, &raw const (*this).end_state_id) {
            {
                rt::temp!(t, Status);
                internal_error(
                    t.p(),
                    string_view::of(c"DFA path doesn't end in the end state."),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        216,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    ),
                );
                <StatusOr<string>>::construct_from_status(ret, t.live());
            }
            return;
        }
        <StatusOr<string>>::construct_from_u(ret, &raw mut result);
    }

    /// Given a state and the next input character, try to match the character and
    /// return the index in State::next. Return `nullopt` if the matching fails.
    pub unsafe fn next_state(
        this: *const Self,
        cur_state: *const RegexpDFAState,
        input_chars: *const vector<i16, allocator<i16>>,
        cur_index: *mut usize,
    ) -> optional<i32> {
        let iter = lower_bound_with_comp::<
            __wrap_iter<*const StateTransition>,
            vector<i16, allocator<i16>>,
            NextStateClosure,
        >(
            vector::<StateTransition, allocator<StateTransition>>::begin(&raw const (*cur_state).next),
            vector::<StateTransition, allocator<StateTransition>>::end(&raw const (*cur_state).next),
            input_chars,
            NextStateClosure { cur_index: *cur_index },
        );
        if eq_wrap_iter_wrap_iter::<StateTransition>(
            iter,
            vector::<StateTransition, allocator<StateTransition>>::end(&raw const (*cur_state).next),
        ) || vector::<i16, allocator<i16>>::size(&raw const (*iter.arrow()).chars_to_match)
            > vector::<i16, allocator<i16>>::size(input_chars).wrapping_sub(*cur_index)
        {
            return optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        for i in 0..vector::<i16, allocator<i16>>::size(&raw const (*iter.arrow()).chars_to_match) {
            if *vector::<i16, allocator<i16>>::index(&raw const (*iter.arrow()).chars_to_match, i)
                != *vector::<i16, allocator<i16>>::index(input_chars, (*cur_index).wrapping_add(i))
            {
                return optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
            }
        }
        *cur_index =
            (*cur_index).wrapping_add(vector::<i16, allocator<i16>>::size(&raw const (*iter.arrow()).chars_to_match));
        optional::from_v(distance_2::<__wrap_iter<*const StateTransition>, *const StateTransition>(
            vector::<StateTransition, allocator<StateTransition>>::begin(&raw const (*cur_state).next),
            iter,
        ) as i32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NextStateClosure {
    pub cur_index: usize,
}

impl NextStateClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        transition: *const StateTransition,
        chars: *const vector<i16, allocator<i16>>,
    ) -> bool {
        let compare_size = vector::<i16, allocator<i16>>::size(&raw const (*transition).chars_to_match)
            .min(vector::<i16, allocator<i16>>::size(chars).wrapping_sub((*this).cur_index));
        {
            rt::temp!(t, LogMessageFatal);
            if !(compare_size != 0) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    230,
                    c"compare_size != 0".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<20>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"Nothing to compare!\0"),
                ));
            }
        }
        for i in 0..compare_size {
            if *vector::<i16, allocator<i16>>::index(&raw const (*transition).chars_to_match, i)
                == *vector::<i16, allocator<i16>>::index(chars, (*this).cur_index.wrapping_add(i))
            {
                continue;
            }
            return *vector::<i16, allocator<i16>>::index(&raw const (*transition).chars_to_match, i)
                < *vector::<i16, allocator<i16>>::index(chars, (*this).cur_index.wrapping_add(i));
        }
        false
    }
}

rt::forward!(NextStateClosure as CallWithNeedle<StateTransition, *const vector<i16, allocator<i16>>, StateTransition>: call(this: *const Self, transition: *const StateTransition, chars: *const vector<i16, allocator<i16>>) -> bool = Self::call);

impl RegexpDFA {
    pub unsafe fn compile_regexp(regexp: string_view) -> unique_ptr<Prog, default_delete<Prog>> {
        // Build the RegexpDFA for only full match.
        rt::scoped!(string, full_text_regexp = string::with_t(regexp, rt::zeroed!(allocator<i8>)));
        if regexp.empty() || *regexp.index(0) as u8 != b'^' {
            {
                rt::temp!(t, string);
                add_str_copy(t.p(), c"^".as_ptr(), &raw const full_text_regexp);
                string::assign_move(&raw mut full_text_regexp, t.live());
            }
        }
        if *string::back_mut(&raw mut full_text_regexp) as u8 != b'$' {
            string::add_assign_2(&raw mut full_text_regexp, c"$".as_ptr());
        }
        let re = Regexp::parse(
            string::to_string_view(&raw const full_text_regexp),
            Regexp::LIKE_PERL,
            std::ptr::null_mut::<RegexpStatus>(),
        );
        // Is the regexp valid?
        {
            rt::temp!(t, LogMessageFatal);
            if !!re.is_null() {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    262,
                    c"re != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<32>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Invalid RE2 regular expression.\0"),
                ));
            }
        }
        let prog = Regexp::compile_to_prog(re, 0);
        {
            rt::temp!(t, LogMessageFatal);
            if !!prog.is_null() {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    264,
                    c"prog != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<24>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"RE2 compilation failed!\0"),
                ));
            }
        }
        Regexp::decref(re);
        unique_ptr::with_p(prog)
    }

    pub unsafe fn build_entire_dfa(this: *mut Self, mut compiled_regexp: unique_ptr<Prog, default_delete<Prog>>) {
        let _compiled_regexp = rt::guard(&raw mut compiled_regexp);
        // Transition table for the states.
        rt::scoped!(VectorI32Vector, transition_table = VectorI32Vector::new());
        // Whether the state is a end state.
        rt::scoped!(VectorBool, end_vec = VectorBool::new());
        // Full match has no effect on re2::Prog::build_entire_dfa.
        let state_n: i32 = {
            rt::temp!(t, function_5<*const __policy_storage, *const i32, bool>);
            Prog::build_entire_dfa(compiled_regexp.arrow(), ProgMatchKind::FirstMatch, {
                function_5::<*const __policy_storage, *const i32, bool>::construct::<BuildEntireDFAClosure>(
                    t.p(),
                    BuildEntireDFAClosure {
                        transition_table: &raw mut transition_table,
                        compiled_regexp: &raw mut compiled_regexp,
                        end_vec: &raw mut end_vec,
                    },
                );
                t.live()
            })
        };
        vector::<RegexpDFAState, allocator<RegexpDFAState>>::resize_usize_3(&raw mut (*this).states, state_n as usize);
        let dead_state: i32 = -1;
        // Construct our own DFA graph.
        for i in 0..state_n {
            let transition_vec = VectorI32Vector::index_mut(&raw mut transition_table, i as usize);
            let state =
                vector::<RegexpDFAState, allocator<RegexpDFAState>>::index_mut(&raw mut (*this).states, i as usize);
            let mut j: i32 = 0;
            while (j.wrapping_add(1) as usize) < vector::<i32, allocator<i32>>::size(transition_vec) {
                'next: {
                    // If `transition_vec[bytemap_idx] == state_id` at state `s`, it means
                    // that given a character `c` whose bytemap index is `bytemap_idx`,
                    // `s` will transition into state with id `state_id`. The bytemap index
                    // that equals `bytemap_range()` means the end of the string.

                    let next_state_id = *vector::<i32, allocator<i32>>::index_mut(transition_vec, j as usize);
                    if next_state_id == dead_state {
                        break 'next;
                    }
                    for c in 0..256i16 {
                        if j == *Prog::bytemap(compiled_regexp.arrow()).offset(c as isize) as i32 {
                            vector::<StateTransition, allocator<StateTransition>>::push_back_move_6(
                                &raw mut (*state).next,
                                &mut rt::scoped(StateTransition {
                                    chars_to_match: vector::<i16, allocator<i16>>::from_initializer_list(
                                        initializer_list::of(&[c]),
                                    ),
                                    next_state_id,
                                })
                                .0,
                            );
                        }
                    }
                }
                j = j.wrapping_add(1);
            }
            let final_state_id = *vector::<i32, allocator<i32>>::back_mut(transition_vec);
            if final_state_id != dead_state {
                vector::<StateTransition, allocator<StateTransition>>::push_back_move_6(
                    &raw mut (*state).next,
                    &mut rt::scoped(StateTransition {
                        chars_to_match: vector::<i16, allocator<i16>>::from_initializer_list(initializer_list::of(&[
                            Self::END_OF_STRING,
                        ])),
                        next_state_id: final_state_id,
                    })
                    .0,
                );
            }
            // Sort State::next so that we can use binary search in matching.
            sort_state_transition(
                vector::<StateTransition, allocator<StateTransition>>::begin_mut(&raw mut (*state).next),
                vector::<StateTransition, allocator<StateTransition>>::end_mut(&raw mut (*state).next),
                |a: *const StateTransition, b: *const StateTransition| {
                    *vector::<i16, allocator<i16>>::front(&raw const (*a).chars_to_match)
                        < *vector::<i16, allocator<i16>>::front(&raw const (*b).chars_to_match)
                },
            );
            if VectorBool::index_mut(&raw mut end_vec, i as usize).to_bool() {
                (*this).end_state_id = i;
            }
            {
                rt::temp!(t, LogMessageFatal);
                if !(!VectorBool::index_mut(&raw mut end_vec, i as usize).to_bool()
                    || vector::<StateTransition, allocator<StateTransition>>::empty(&raw const (*state).next))
                {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                        326,
                        c"(!end_vec[i] || state.next.empty())".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8::<42>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"An end state must have no outgoing edges!\0"),
                    ));
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildEntireDFAClosure {
    pub transition_table: *mut VectorI32Vector,
    pub compiled_regexp: *mut unique_ptr<Prog, default_delete<Prog>>,
    pub end_vec: *mut VectorBool,
}

impl BuildEntireDFAClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut next: *const i32, match_: bool) {
        {
            rt::temp!(t, LogMessageFatal);
            if !!next.is_null() {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    278,
                    c"next != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<312>(LogMessage::shl_i8::<40>(LogMessage::internal_stream(t.live() as *mut LogMessage), rt::literal(b"[Failed precondition] Incorrect usage: \0")), rt::literal(b"The memory budget for building the state machine (DFA) for the given regular expression has been exhausted. You might try to reduce the number of states by using more specific character classes (e.g., [[:alpha:]] instead of `.`, i.e., any character) in your regular expression, or wait until the issue is fixed.\0")));
            }
        }
        VectorI32Vector::emplace_back_9::<*const i32, *const i32, *mut *const i32, *const i32>(
            (*this).transition_table,
            &raw mut next,
            &mut next.offset(Prog::bytemap_range((*(*this).compiled_regexp).arrow()) as isize).add(1),
        );
        VectorBool::push_back((*this).end_vec, &raw const match_);
    }
}

rt::forward!(BuildEntireDFAClosure as Call<*const i32, bool>: call(this: *const Self, next: *const i32, match_: bool) = Self::call);

impl RegexpDFA {
    /// Assign weights (the probability of being picked during random walk)
    /// for edges of the DFA so that very long strings are less likely.  All the
    /// edge weights of a state sums to 1.  A node is "safe" if it has an high
    /// chance (currently at least 50%, defined by `kProbToSafeNode`) to reach
    /// closer to the end state. We separate the edges into safe and unsafe ones.
    /// The safe edges transition to safe nodes. First we mark every end
    /// states/nodes as safe nodes. Next we start BFS from the safe nodes. For each
    /// node to be handled during the exploration, we assign
    /// `kProbToSafeNode/num_safe_edges` to each safe edge and `(1 -
    /// kProbToSafeNode)/num_of_unsafe_edges` to the unsafe ones. After that we can
    /// mark the node as safe because it has now at least 50% chance to go to
    /// another safe node, which is closer to the end nodes.
    pub unsafe fn compute_edge_weights(this: *mut Self) {
        let prob_to_safe_node: f64 = 0.5;
        // A graph to record the predecessor states for every state.
        rt::scoped!(vector<VectorBool, allocator<VectorBool>>, is_predecessor = {
            let t = false;
            rt::temp!(t_2, VectorBool);
            vector::<VectorBool, allocator<VectorBool>>::with_n_and_x_bool(vector::<RegexpDFAState, allocator<RegexpDFAState>>::size(&raw const (*this).states), {
                VectorBool::construct_with_x(t_2.p(), vector::<RegexpDFAState, allocator<RegexpDFAState>>::size(&raw const (*this).states), &raw const t);
                t_2.live()
            })
        });
        let mut i: i32 = 0;
        while (i as usize) < vector::<RegexpDFAState, allocator<RegexpDFAState>>::size(&raw const (*this).states) {
            let range = &raw mut (*vector::<RegexpDFAState, allocator<RegexpDFAState>>::index_mut(
                &raw mut (*this).states,
                i as usize,
            ))
            .next;
            for transition in rt::each(
                vector::<StateTransition, allocator<StateTransition>>::begin_mut(range).__i,
                vector::<StateTransition, allocator<StateTransition>>::end_mut(range).__i,
            ) {
                __bit_reference::<VectorBool>::assign(
                    &mut VectorBool::index_mut(
                        vector::<VectorBool, allocator<VectorBool>>::index_mut(
                            &raw mut is_predecessor,
                            (*transition).next_state_id as usize,
                        ),
                        i as usize,
                    ),
                    true,
                );
            }
            i = i.wrapping_add(1);
        }
        rt::object!(
            is_safe_node = VectorBool::construct_with_x(
                vector::<RegexpDFAState, allocator<RegexpDFAState>>::size(&raw const (*this).states),
                &false
            )
        );
        // Starting from the end state, BFS to make all the state safe.
        rt::scoped!(queue<i32, deque<i32>>, q = queue::<i32, deque<i32>>::new());
        queue::<i32, deque<i32>>::push_copy(&raw mut q, &raw const (*this).end_state_id);
        loop {
            'next: {
                let state_id = *queue::<i32, deque<i32>>::front::<128>(&raw mut q);
                queue::<i32, deque<i32>>::pop_2::<128>(&raw mut q);
                if VectorBool::index_mut(is_safe_node, state_id as usize).to_bool() {
                    break 'next;
                }
                let mut j: i32 = 0;
                while (j as usize)
                    < vector::<RegexpDFAState, allocator<RegexpDFAState>>::size(&raw const (*this).states)
                {
                    if VectorBool::index_mut(
                        vector::<VectorBool, allocator<VectorBool>>::index_mut(
                            &raw mut is_predecessor,
                            state_id as usize,
                        ),
                        j as usize,
                    )
                    .to_bool()
                    {
                        queue::<i32, deque<i32>>::push_copy(&raw mut q, &raw const j);
                    }
                    j = j.wrapping_add(1);
                }
                let state = vector::<RegexpDFAState, allocator<RegexpDFAState>>::index_mut(
                    &raw mut (*this).states,
                    state_id as usize,
                );
                rt::scoped!(vector<i32, allocator<i32>>, edge_to_safe_nodes = vector::<i32, allocator<i32>>::new());
                rt::scoped!(vector<i32, allocator<i32>>, edge_to_unsafe_nodes = vector::<i32, allocator<i32>>::new());
                let mut j: i32 = 0;
                while (j as usize)
                    < vector::<StateTransition, allocator<StateTransition>>::size(&raw const (*state).next)
                {
                    if VectorBool::index_mut(
                        is_safe_node,
                        (*vector::<StateTransition, allocator<StateTransition>>::index_mut(
                            &raw mut (*state).next,
                            j as usize,
                        ))
                        .next_state_id as usize,
                    )
                    .to_bool()
                    {
                        vector::<i32, allocator<i32>>::push_back_copy(&raw mut edge_to_safe_nodes, j);
                    } else {
                        vector::<i32, allocator<i32>>::push_back_copy(&raw mut edge_to_unsafe_nodes, j);
                    }
                    j = j.wrapping_add(1);
                }
                {
                    rt::temp!(t, LogMessageFatal);
                    if !(state_id == (*this).end_state_id
                        || !vector::<i32, allocator<i32>>::empty(&raw const edge_to_safe_nodes))
                    {
                        construct_with_file_and_failure_msg(
                            t.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                            363,
                            c"state_id == end_state_id_ || !edge_to_safe_nodes.empty()".as_ptr(),
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_i8::<48>(
                            LogMessage::internal_stream(t.live() as *mut LogMessage),
                            rt::literal(b"A non-end node must have at least one safe edge\0"),
                        ));
                    }
                }
                let probability_to_safe_node: f64 =
                    if vector::<i32, allocator<i32>>::empty(&raw const edge_to_unsafe_nodes) {
                        1.0
                    } else {
                        prob_to_safe_node
                    };
                // Distribute `probability_to_safe_node` evenly to every edge that leads
                // to a safe node. Also distribute 1-`probability_to_safe_node` to the
                // unsafe edges.
                rt::scoped!(vector<f64, allocator<f64>>, edge_weights = vector::<f64, allocator<f64>>::with_n(vector::<StateTransition, allocator<StateTransition>>::size(&raw const (*state).next)));
                for edge_index in rt::values(
                    vector::<i32, allocator<i32>>::begin_mut(&raw mut edge_to_safe_nodes).__i,
                    vector::<i32, allocator<i32>>::end_mut(&raw mut edge_to_safe_nodes).__i,
                ) {
                    *vector::<f64, allocator<f64>>::index_mut(&raw mut edge_weights, edge_index as usize) =
                        probability_to_safe_node
                            / vector::<i32, allocator<i32>>::size(&raw const edge_to_safe_nodes) as f64;
                }
                for edge_index in rt::values(
                    vector::<i32, allocator<i32>>::begin_mut(&raw mut edge_to_unsafe_nodes).__i,
                    vector::<i32, allocator<i32>>::end_mut(&raw mut edge_to_unsafe_nodes).__i,
                ) {
                    *vector::<f64, allocator<f64>>::index_mut(&raw mut edge_weights, edge_index as usize) = (1.0
                        - probability_to_safe_node)
                        / vector::<i32, allocator<i32>>::size(&raw const edge_to_unsafe_nodes) as f64;
                }
                __bit_reference::<VectorBool>::assign(
                    &mut VectorBool::index_mut(is_safe_node, state_id as usize),
                    true,
                );
                {
                    rt::temp!(t, discrete_distribution);
                    discrete_distribution::construct_with_begin(
                        t.p(),
                        vector::<f64, allocator<f64>>::begin_mut(&raw mut edge_weights),
                        vector::<f64, allocator<f64>>::end_mut(&raw mut edge_weights),
                    );
                    discrete_distribution::assign_move(&raw mut (*state).edge_weight_distribution, t.live());
                }
            }
            if queue::<i32, deque<i32>>::empty(&raw const q) {
                break;
            }
        }
    }

    /// Compress the DFA so that every state except the end states have at least
    /// two outgoing states. With this condition, every non-ending states are good
    /// candidates for mutation.
    /// Compress a state if the state has only one outgoing state. For example, if we
    /// have S0-(a)->S1-(b)->S2, then we can compress S1 to S0 and get S0-(ab)->S2.
    /// We do so by setting S0's outgoing edge to S2 and append S1's matching
    /// characters to S0's edge.
    pub unsafe fn compress_states(this: *mut Self) {
        rt::object!(
            is_dead_state = VectorBool::construct_with_x(
                vector::<RegexpDFAState, allocator<RegexpDFAState>>::size(&raw const (*this).states),
                &false
            )
        );
        // Skip the start state as it should never be compressed.
        let mut i: usize = 1;
        while i < vector::<RegexpDFAState, allocator<RegexpDFAState>>::size(&raw const (*this).states) {
            'next: {
                let state = vector::<RegexpDFAState, allocator<RegexpDFAState>>::index_mut(&raw mut (*this).states, i);
                if vector::<StateTransition, allocator<StateTransition>>::size(&raw const (*state).next) != 1 {
                    break 'next;
                }
                let parts = vector::<StateTransition, allocator<StateTransition>>::index_mut(&raw mut (*state).next, 0)
                    as *const StateTransition;
                {
                    rt::temp!(t, LogMessageFatal);
                    if !((*parts).next_state_id as usize != i) {
                        construct_with_file_and_failure_msg(
                            t.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                            399,
                            c"next_state_id != i".as_ptr(),
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_i8::<59>(
                            LogMessage::internal_stream(t.live() as *mut LogMessage),
                            rt::literal(b"A self-loop state should have at least two outgoing edges.\0"),
                        ));
                    }
                }
                let mut j: usize = 0;
                while j < vector::<RegexpDFAState, allocator<RegexpDFAState>>::size(&raw const (*this).states) {
                    let range = &raw mut (*vector::<RegexpDFAState, allocator<RegexpDFAState>>::index_mut(
                        &raw mut (*this).states,
                        j,
                    ))
                    .next;
                    let mut begin = vector::<StateTransition, allocator<StateTransition>>::begin_mut(range);
                    let end = vector::<StateTransition, allocator<StateTransition>>::end_mut(range);
                    while !eq_wrap_iter::<StateTransition>(begin, end) {
                        let parts_2 = begin.deref();
                        if (*parts_2).next_state_id as usize == i {
                            vector::<i16, allocator<i16>>::insert_copy_with_last_wrap_iter_ptr(
                                &raw mut (*parts_2).chars_to_match,
                                __wrap_iter::<*const i16>::from_ptr(vector::<i16, allocator<i16>>::end_mut(
                                    &raw mut (*parts_2).chars_to_match,
                                )),
                                vector::<i16, allocator<i16>>::begin(&raw const (*parts).chars_to_match),
                                vector::<i16, allocator<i16>>::end(&raw const (*parts).chars_to_match),
                            );
                            (*parts_2).next_state_id = (*parts).next_state_id;
                        }
                        __wrap_iter::<*mut StateTransition>::inc(&raw mut begin);
                    }
                    j += 1;
                }
                __bit_reference::<VectorBool>::assign(&mut VectorBool::index_mut(is_dead_state, i), true);
            }
            i += 1;
        }
        // Remove dead states.
        rt::scoped!(FlatHashMapI32I32, state_id_map = FlatHashMapI32I32::new_2());
        let mut live_state_num: i32 = 0;
        let mut i: i32 = 0;
        while (i as usize) < vector::<RegexpDFAState, allocator<RegexpDFAState>>::size(&raw const (*this).states) {
            'next: {
                if VectorBool::index_mut(is_dead_state, i as usize).to_bool() {
                    break 'next;
                }
                *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<i32, i32>>>::index_flat_hash_map_policy_2(
                    &raw mut state_id_map.base,
                    &raw const i,
                ) = live_state_num;
                if RegexpDFAState::is_end_state(vector::<RegexpDFAState, allocator<RegexpDFAState>>::index_mut(
                    &raw mut (*this).states,
                    i as usize,
                )) {
                    (*this).end_state_id = live_state_num;
                }
                if live_state_num != i {
                    RegexpDFAState::assign_move(
                        vector::<RegexpDFAState, allocator<RegexpDFAState>>::index_mut(
                            &raw mut (*this).states,
                            live_state_num as usize,
                        ),
                        vector::<RegexpDFAState, allocator<RegexpDFAState>>::index_mut(
                            &raw mut (*this).states,
                            i as usize,
                        ),
                    );
                }
                live_state_num = live_state_num.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        vector::<RegexpDFAState, allocator<RegexpDFAState>>::resize_usize_3(
            &raw mut (*this).states,
            live_state_num as usize,
        );
        // Fix the indexes in `states`.
        for state in rt::each(
            vector::<RegexpDFAState, allocator<RegexpDFAState>>::begin_mut(&raw mut (*this).states).__i,
            vector::<RegexpDFAState, allocator<RegexpDFAState>>::end_mut(&raw mut (*this).states).__i,
        ) {
            for transition_edge in rt::each(
                vector::<StateTransition, allocator<StateTransition>>::begin_mut(&raw mut (*state).next).__i,
                vector::<StateTransition, allocator<StateTransition>>::end_mut(&raw mut (*state).next).__i,
            ) {
                (*transition_edge).next_state_id =
                    *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<i32, i32>>>::index_flat_hash_map_policy_2(
                        &raw mut state_id_map.base,
                        &raw const (*transition_edge).next_state_id,
                    );
            }
        }
    }
}
