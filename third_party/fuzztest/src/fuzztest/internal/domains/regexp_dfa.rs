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

use crate::imports::ctor_i8_ptr_i32_i8_ptr;
use crate::lib::__algorithm::reverse::__Cr_reverse_T_T_54_97efd;
use crate::lib::__bit_reference::__bit_reference;
use crate::lib::__functional::function::__Cr_function_fn_6c94f;
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_c1179;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_Prog;
use crate::lib::__optional::comparison::{__Cr_op_eq_T_T_206_3472d, op_ne};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    __Cr_vector_Edge_d92ad, vector_LastEdgeAndCounter, vector_State, vector_StateTransition, vector_f64, vector_i16,
    vector_i32, vector_optional_i32, vector_vector_LastEdgeAndCounter, vector_vector_bool, vector_vector_i32,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::initializer_list::initializer_list;
use crate::lib::queue::queue_i32;
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::discrete_distribution::discrete_distribution;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{Bernoulli_BitGenRef_ref, Uniform_i32_BitGenRef_ref};
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::test_::unittests::copies::lib::__algorithm::lower_bound::lower_bound_7de0;
use crate::test_::unittests::copies::lib::__algorithm::sort::sort_d893;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::flat_hash_map_i32_i32_Hash_i32_bb20;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_FlatHashMapPolicy_i32_i32;
use crate::third_party::abseil_cpp::absl::status::status::{InternalError, InvalidArgumentError, Status};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::re2::src::re2::prog::Prog;
use crate::third_party::re2::src::re2::regexp::{Regexp, RegexpStatus};

impl RegexpDFA {
    pub unsafe fn Create(ret: *mut Self, regexp: basic_string_view<i8, char_traits_i8>) {
        *ret = Self::new();
        let _dfa = rt::guard(ret);
        Self::BuildEntireDFA(ret, Self::CompileRegexp(regexp));
        Self::CompressStates(ret);
        Self::ComputeEdgeWeights(ret);
        core::mem::forget(_dfa);
    }

    pub unsafe fn GenerateString(ret: *mut basic_string<i8>, this: *mut Self, mut prng: BitGenRef) {
        <basic_string<i8>>::ctor(ret);
        let _result = rt::guard(ret);
        let mut state = vector_State::front(&raw mut (*this).states_);
        while !RegexpDFA_State::is_end_state(state) {
            // Pick a random next state by weight.
            let rand_index =
                discrete_distribution::call_BitGenRef(&raw mut (*state).edge_weight_distribution, &raw mut prng);
            let parts = vector_StateTransition::op_index(&raw mut (*state).next, rand_index as usize)
                as *const RegexpDFA_State_StateTransition;
            <basic_string<i8>>::insert___wrap_iter_const_i16_ptr_0(
                ret,
                __wrap_iter::<*const i8>::new_T_56(<basic_string<i8>>::end(ret)),
                vector_i16::begin_const(&raw const (*parts).chars_to_match),
                vector_i16::end_const(&raw const (*parts).chars_to_match),
            );
            state = vector_State::op_index(&raw mut (*this).states_, (*parts).next_state_id as usize);
            if RegexpDFA_State::is_end_state(state) {
                {
                    rt::temp!(t_1, LogMessageFatal);
                    if *vector_i16::back_const(&raw const (*parts).chars_to_match) != Self::kEndOfString {
                        ctor_i8_ptr_i32_i8_ptr(
                            t_1.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                            59,
                            c"fragment.back() == kEndOfString".as_ptr(),
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<59>(
                            LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                            c"The last character leading to the end state should be EOS!".as_ptr() as *const [i8; 59],
                        ));
                    }
                }
                <basic_string<i8>>::pop_back(ret);
                break;
            }
        }
        core::mem::forget(_result);
    }

    /// Randomly walk from the state of `from_state_id` to any state of
    /// `to_state_ids` or an end state.
    pub unsafe fn FindPath(
        ret: *mut __Cr_vector_Edge_d92ad,
        this: *mut Self,
        from_state_id: i32,
        to_state_ids: *const vector_optional_i32,
        mut prng: BitGenRef,
    ) {
        *ret = __Cr_vector_Edge_d92ad::new();
        let _path = rt::guard(ret);
        let mut cur_state_id = from_state_id;
        let mut cur_state = vector_State::op_index(&raw mut (*this).states_, cur_state_id as usize);
        {
            rt::temp!(t_1, LogMessageFatal);
            if RegexpDFA_State::is_end_state(cur_state) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    74,
                    c"!cur_state->is_end_state()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<43>(
                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                    c"Cannot start a DFA path from an end state!".as_ptr() as *const [i8; 43],
                ));
            }
        }
        loop {
            // Pick a random next state.
            let offset =
                discrete_distribution::call_BitGenRef(&raw mut (*cur_state).edge_weight_distribution, &raw mut prng);
            __Cr_vector_Edge_d92ad::__Cr_push_back_T_780bf(
                ret,
                RegexpDFA_Edge { from_state_id: cur_state_id, edge_index: offset },
            );
            let parts = vector_StateTransition::op_index(&raw mut (*cur_state).next, offset as usize)
                as *const RegexpDFA_State_StateTransition;
            cur_state_id = (*parts).next_state_id;
            cur_state = vector_State::op_index(&raw mut (*this).states_, cur_state_id as usize);
            // Reached an end state or found a state in the original path?
            if RegexpDFA_State::is_end_state(cur_state)
                || (*vector_optional_i32::op_index_const(to_state_ids, cur_state_id as usize))
                    .base
                    .base
                    .base
                    .base
                    .base
                    .__Cr_has_value_const_bef97()
            {
                __Cr_vector_Edge_d92ad::__Cr_push_back_T_780bf(
                    ret,
                    RegexpDFA_Edge { from_state_id: cur_state_id, edge_index: -1 },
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
    pub unsafe fn FindPathWithinLengthDFS(
        ret: *mut __Cr_vector_Edge_d92ad,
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
        rt::local!(last_edges_and_counters, vector_vector_LastEdgeAndCounter);
        {
            rt::temp!(t_1, vector_LastEdgeAndCounter);
            vector_vector_LastEdgeAndCounter::__Cr_ctor_usize_T_13443(
                last_edges_and_counters,
                vector_State::size(&raw const (*this).states_),
                {
                    vector_LastEdgeAndCounter::__Cr_ctor_usize_fe090(t_1.p(), length.wrapping_add(1) as usize);
                    t_1.live()
                },
            );
        }
        let _last_edges_and_counters = rt::guard(last_edges_and_counters);
        // Randomness for DFS. Instead of always starting to explore from edge index
        // 0, we start with a different random offset for each state.
        let mut rand_edge_offsets = vector_i32::new();
        let _rand_edge_offsets = rt::guard(&raw mut rand_edge_offsets);
        vector_i32::__Cr_reserve_usize_4df19(
            &raw mut rand_edge_offsets,
            vector_State::size(&raw const (*this).states_),
        );
        for state in rt::each(
            vector_State::begin(&raw mut (*this).states_).__i_,
            vector_State::end(&raw mut (*this).states_).__i_,
        ) {
            vector_i32::__Cr_push_back_T_780bf(
                &raw mut rand_edge_offsets,
                Uniform_i32_BitGenRef_ref(
                    &raw mut prng,
                    0,
                    vector_StateTransition::size(&raw const (*state).next) as i32,
                ),
            );
        }
        rt::local!(stack, __Cr_vector_Edge_d92ad);
        __Cr_vector_Edge_d92ad::__Cr_ctor_T_494ed(
            stack,
            initializer_list::<RegexpDFA_Edge> {
                __begin_: &[RegexpDFA_Edge { from_state_id, edge_index: 0 }] as *const [RegexpDFA_Edge; 1]
                    as *const RegexpDFA_Edge,
                __size_: 1,
            },
        );
        let _stack = rt::guard(stack);
        loop {
            'next: {
                let parts = *__Cr_vector_Edge_d92ad::back(stack);
                if parts.edge_index as usize
                    == vector_StateTransition::size(
                        &raw const (*vector_State::op_index(&raw mut (*this).states_, parts.from_state_id as usize))
                            .next,
                    )
                {
                    __Cr_vector_Edge_d92ad::__Cr_pop_back_a6347(stack);
                    break 'next;
                }
                let p_2 = &raw mut (*__Cr_vector_Edge_d92ad::back(stack)).edge_index;
                *p_2 = (*p_2).wrapping_add(1);
                let current_path_length = __Cr_vector_Edge_d92ad::size(stack) as i32;
                let real_edge_index: i32 = rt::rem(
                    parts
                        .edge_index
                        .wrapping_add(*vector_i32::op_index(&raw mut rand_edge_offsets, parts.from_state_id as usize)),
                    vector_StateTransition::size(
                        &raw const (*vector_State::op_index(&raw mut (*this).states_, parts.from_state_id as usize))
                            .next,
                    ) as i32,
                );
                let next_state_id = (*vector_StateTransition::op_index(
                    &raw mut (*vector_State::op_index(&raw mut (*this).states_, parts.from_state_id as usize)).next,
                    real_edge_index as usize,
                ))
                .next_state_id;
                let p_3 = &raw mut (*vector_LastEdgeAndCounter::op_index(
                    vector_vector_LastEdgeAndCounter::op_index(last_edges_and_counters, next_state_id as usize),
                    current_path_length as usize,
                ))
                .counter;
                *p_3 = (*p_3).wrapping_add(1);
                let n_path_of_current_length = *p_3;
                // Reservoir Sampling.
                if Bernoulli_BitGenRef_ref(&raw mut prng, 1.0 / n_path_of_current_length as f64) {
                    __Cr_optional_15d95::<RegexpDFA_Edge>::__Cr_op_assign_T_444_1bbeb(
                        &raw mut (*vector_LastEdgeAndCounter::op_index(
                            vector_vector_LastEdgeAndCounter::op_index(last_edges_and_counters, next_state_id as usize),
                            current_path_length as usize,
                        ))
                        .edge,
                        RegexpDFA_Edge { from_state_id: parts.from_state_id, edge_index: real_edge_index },
                    );
                }
                if n_path_of_current_length == 1 && current_path_length != length {
                    __Cr_vector_Edge_d92ad::__Cr_push_back_T_780bf(
                        stack,
                        RegexpDFA_Edge { from_state_id: next_state_id, edge_index: 0 },
                    );
                }
            }
            if __Cr_vector_Edge_d92ad::empty(stack) {
                break;
            }
        }
        let mut candidate_lens = vector_i32::new();
        let _candidate_lens = rt::guard(&raw mut candidate_lens);
        let mut len: i32 = 1;
        while len <= length {
            if (*vector_LastEdgeAndCounter::op_index(
                vector_vector_LastEdgeAndCounter::op_index(last_edges_and_counters, to_state_id as usize),
                len as usize,
            ))
            .edge
            .base
            .base
            .base
            .base
            .base
            .__Cr_has_value_const_bef97()
            {
                vector_i32::__Cr_push_back_T_7444b(&raw mut candidate_lens, len);
            }
            len = len.wrapping_add(1);
        }
        {
            rt::temp!(t_4, LogMessageFatal);
            if vector_i32::empty(&raw const candidate_lens) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_4.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    147,
                    c"!candidate_lens.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<20>(
                    LogMessage::InternalStream(t_4.live() as *mut LogMessage),
                    c"Cannot find a path!".as_ptr() as *const [i8; 20],
                ));
            }
        }
        let mut state_id = to_state_id;
        *ret = __Cr_vector_Edge_d92ad::new();
        let _result = rt::guard(ret);
        let mut len = *vector_i32::op_index(
            &raw mut candidate_lens,
            Uniform_i32_BitGenRef_ref(&raw mut prng, 0, vector_i32::size(&raw const candidate_lens) as i32) as usize,
        );
        while len > 0 {
            __Cr_vector_Edge_d92ad::__Cr_push_back_T_7444b(
                ret,
                *__Cr_optional_15d95::<RegexpDFA_Edge>::__Cr_op_deref_67575(
                    &raw mut (*vector_LastEdgeAndCounter::op_index(
                        vector_vector_LastEdgeAndCounter::op_index(last_edges_and_counters, state_id as usize),
                        len as usize,
                    ))
                    .edge,
                ),
            );
            state_id = (*__Cr_vector_Edge_d92ad::back(ret)).from_state_id;
            len = len.wrapping_sub(1);
        }
        {
            rt::temp!(t_5, LogMessageFatal);
            if state_id != from_state_id {
                ctor_i8_ptr_i32_i8_ptr(
                    t_5.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    157,
                    c"state_id == from_state_id".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<35>(
                    LogMessage::InternalStream(t_5.live() as *mut LogMessage),
                    c"Cannot find a path from from_state".as_ptr() as *const [i8; 35],
                ));
            }
        }
        __Cr_reverse_T_T_54_97efd::<RegexpDFA_Edge>(
            __Cr_vector_Edge_d92ad::begin(ret),
            __Cr_vector_Edge_d92ad::end(ret),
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
pub struct RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    pub edge: __Cr_optional_15d95<RegexpDFA_Edge>,
    pub counter: i32,
}

impl RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    #[inline]
    pub unsafe fn new() -> Self { Self { edge: __Cr_optional_15d95::<RegexpDFA_Edge>::__Cr_new_0c043(), counter: 0 } }
}

impl RegexpDFA {
    pub unsafe fn StringToPath(
        ret: *mut StatusOr<__Cr_vector_Edge_d92ad>,
        this: *const Self,
        s: basic_string_view<i8, char_traits_i8>,
    ) {
        let mut path = __Cr_vector_Edge_d92ad::new();
        let _path = rt::guard(&raw mut path);
        let mut state_id: i32 = 0;
        let mut characters = vector_i16::new();
        let _characters = rt::guard(&raw mut characters);
        vector_i16::__Cr_reserve_usize_4df19(&raw mut characters, s.size());
        for c in rt::values(s.begin().__i_, s.end().__i_) {
            vector_i16::__Cr_push_back_T_780bf(&raw mut characters, c as u8 as i16);
        }
        vector_i16::__Cr_push_back_T_7444b(&raw mut characters, Self::kEndOfString);
        let mut cur_index: usize = 0;
        while cur_index < vector_i16::size(&raw const characters) {
            let mut edge_index = Self::NextState(
                this,
                vector_State::op_index_const(&raw const (*this).states_, state_id as usize),
                &raw const characters,
                &raw mut cur_index,
            );
            if !edge_index.base.base.base.base.base.__Cr_has_value_const_bef97() {
                {
                    rt::temp!(t_1, Status);
                    InternalError(
                        t_1.p(),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Error while matching a string with a DFA.".as_ptr(),
                            __size_: 41,
                            _of: std::marker::PhantomData,
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            178,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                        ),
                    );
                    <StatusOr<__Cr_vector_Edge_d92ad>>::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            __Cr_vector_Edge_d92ad::__Cr_push_back_T_780bf(
                &raw mut path,
                RegexpDFA_Edge {
                    from_state_id: state_id,
                    edge_index: *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut edge_index),
                },
            );
            state_id = (*vector_StateTransition::op_index_const(
                &raw const (*vector_State::op_index_const(&raw const (*this).states_, state_id as usize)).next,
                *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut edge_index) as usize,
            ))
            .next_state_id;
        }
        if !RegexpDFA_State::is_end_state(vector_State::op_index_const(&raw const (*this).states_, state_id as usize)) {
            {
                rt::temp!(t_2, Status);
                InvalidArgumentError(
                    t_2.p(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Didn't reach an end state while matching a string with a DFA.".as_ptr(),
                        __size_: 61,
                        _of: std::marker::PhantomData,
                    },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        184,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    ),
                );
                <StatusOr<__Cr_vector_Edge_d92ad>>::absl_ctor_Status_ref_374_99855(ret, t_2.live());
            }
            return;
        }
        if cur_index != vector_i16::size(&raw const characters) || __Cr_vector_Edge_d92ad::empty(&raw const path) {
            {
                rt::temp!(t_3, Status);
                InternalError(
                    t_3.p(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Impossible case while matching a string with a DFA!".as_ptr(),
                        __size_: 51,
                        _of: std::marker::PhantomData,
                    },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        188,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    ),
                );
                <StatusOr<__Cr_vector_Edge_d92ad>>::absl_ctor_Status_ref_374_99855(ret, t_3.live());
            }
            return;
        }
        <StatusOr<__Cr_vector_Edge_d92ad>>::absl_ctor_T_442_8166d(ret, &raw mut path);
    }

    pub unsafe fn PathToString(
        ret: *mut StatusOr<basic_string<i8>>,
        this: *const Self,
        path: *const __Cr_vector_Edge_d92ad,
    ) {
        rt::local!(result, basic_string<i8>);
        <basic_string<i8>>::ctor(result);
        let _result = rt::guard(result);
        let mut next_state_id = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        let mut begin_1 = __Cr_vector_Edge_d92ad::begin_const(path);
        let end_1 = __Cr_vector_Edge_d92ad::end_const(path);
        while !__Cr_op_eq_T_T_1f82b::<RegexpDFA_Edge>(begin_1, end_1) {
            let parts = begin_1.op_deref();
            if (*parts).from_state_id as usize >= vector_State::size(&raw const (*this).states_)
                || (*parts).edge_index as usize
                    >= vector_StateTransition::size(
                        &raw const (*vector_State::op_index_const(
                            &raw const (*this).states_,
                            (*parts).from_state_id as usize,
                        ))
                        .next,
                    )
                || (next_state_id.base.base.base.base.base.__Cr_has_value_const_bef97()
                    && op_ne(&raw const next_state_id, &raw const (*parts).from_state_id))
            {
                {
                    rt::temp!(t_1, Status);
                    InvalidArgumentError(
                        t_1.p(),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Invalid DFA path.".as_ptr(),
                            __size_: 17,
                            _of: std::marker::PhantomData,
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            202,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                        ),
                    );
                    <StatusOr<basic_string<i8>>>::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            let transition = vector_StateTransition::op_index_const(
                &raw const (*vector_State::op_index_const(&raw const (*this).states_, (*parts).from_state_id as usize))
                    .next,
                (*parts).edge_index as usize,
            );
            next_state_id = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd((*transition).next_state_id);
            let fragment = &raw const (*transition).chars_to_match;
            <basic_string<i8>>::insert___wrap_iter_const_i16_ptr_0(
                result,
                __wrap_iter::<*const i8>::new_T_56(<basic_string<i8>>::end(result)),
                vector_i16::begin_const(fragment),
                vector_i16::end_const(fragment),
            );
            if __Cr_op_eq_T_T_206_3472d(&raw const next_state_id, &raw const (*this).end_state_id_) {
                {
                    rt::temp!(t_2, LogMessageFatal);
                    if *vector_i16::back_const(fragment) != Self::kEndOfString {
                        ctor_i8_ptr_i32_i8_ptr(
                            t_2.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                            210,
                            c"fragment.back() == kEndOfString".as_ptr(),
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<59>(
                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                            c"The last character leading to the end state should be EOS!".as_ptr() as *const [i8; 59],
                        ));
                    }
                }
                <basic_string<i8>>::pop_back(result);
            }
            __wrap_iter::<*const RegexpDFA_Edge>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        if op_ne(&raw const next_state_id, &raw const (*this).end_state_id_) {
            {
                rt::temp!(t_3, Status);
                InternalError(
                    t_3.p(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"DFA path doesn't end in the end state.".as_ptr(),
                        __size_: 38,
                        _of: std::marker::PhantomData,
                    },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        216,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    ),
                );
                <StatusOr<basic_string<i8>>>::absl_ctor_Status_ref_374_99855(ret, t_3.live());
            }
            return;
        }
        <StatusOr<basic_string<i8>>>::ctor_string_0(ret, result);
    }

    /// Given a state and the next input character, try to match the character and
    /// return the index in State::next. Return `nullopt` if the matching fails.
    pub unsafe fn NextState(
        this: *const Self,
        cur_state: *const RegexpDFA_State,
        input_chars: *const vector_i16,
        cur_index: *mut usize,
    ) -> __Cr_optional_15d95<i32> {
        let iter = lower_bound_7de0(
            vector_StateTransition::begin_const(&raw const (*cur_state).next),
            vector_StateTransition::end_const(&raw const (*cur_state).next),
            input_chars,
            RegexpDFA_NextState_Lambda { cur_index: *cur_index },
        );
        if __Cr_op_eq_T_T_1f82b::<RegexpDFA_State_StateTransition>(
            iter,
            vector_StateTransition::end_const(&raw const (*cur_state).next),
        ) || vector_i16::size(&raw const (*iter.op_arrow()).chars_to_match)
            > vector_i16::size(input_chars).wrapping_sub(*cur_index)
        {
            return __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
        }
        for i in 0..vector_i16::size(&raw const (*iter.op_arrow()).chars_to_match) {
            if *vector_i16::op_index_const(&raw const (*iter.op_arrow()).chars_to_match, i)
                != *vector_i16::op_index_const(input_chars, (*cur_index).wrapping_add(i))
            {
                return __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
            }
        }
        *cur_index = (*cur_index).wrapping_add(vector_i16::size(&raw const (*iter.op_arrow()).chars_to_match));
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(__Cr_distance_T_T_73_c1179::<RegexpDFA_State_StateTransition>(
            vector_StateTransition::begin_const(&raw const (*cur_state).next),
            iter,
        ) as i32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpDFA_NextState_Lambda {
    pub cur_index: usize,
}

impl RegexpDFA_NextState_Lambda {
    #[inline]
    pub unsafe fn call_StateTransition(
        this: *const Self,
        transition: *const RegexpDFA_State_StateTransition,
        chars: *const vector_i16,
    ) -> bool {
        let compare_size = vector_i16::size(&raw const (*transition).chars_to_match)
            .min(vector_i16::size(chars).wrapping_sub((*this).cur_index));
        {
            rt::temp!(t_1, LogMessageFatal);
            if compare_size == 0 {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    230,
                    c"compare_size != 0".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<20>(
                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                    c"Nothing to compare!".as_ptr() as *const [i8; 20],
                ));
            }
        }
        for i in 0..compare_size {
            if *vector_i16::op_index_const(&raw const (*transition).chars_to_match, i)
                == *vector_i16::op_index_const(chars, (*this).cur_index.wrapping_add(i))
            {
                continue;
            }
            return *vector_i16::op_index_const(&raw const (*transition).chars_to_match, i)
                < *vector_i16::op_index_const(chars, (*this).cur_index.wrapping_add(i));
        }
        false
    }
}

impl RegexpDFA {
    pub unsafe fn CompileRegexp(regexp: basic_string_view<i8, char_traits_i8>) -> unique_ptr_Prog {
        // Build the RegexpDFA for only full match.
        rt::local!(full_text_regexp, basic_string<i8>);
        <basic_string<i8>>::ctor_string_view_0(full_text_regexp, regexp, rt::zeroed!(allocator<i8>));
        let _full_text_regexp = rt::guard(full_text_regexp);
        if regexp.empty() || *regexp.op_index(0) as u8 != b'^' {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"^".as_ptr(), full_text_regexp);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(full_text_regexp, t_1.live());
            }
        }
        if *<basic_string<i8>>::back(full_text_regexp) as u8 != b'$' {
            <basic_string<i8>>::op_add_assign_i8_ptr(full_text_regexp, c"$".as_ptr());
        }
        let re = Regexp::Parse(
            <basic_string<i8>>::to_string_view(full_text_regexp),
            Regexp::LikePerl,
            std::ptr::null_mut::<RegexpStatus>(),
        );
        // Is the regexp valid?
        {
            rt::temp!(t_2, LogMessageFatal);
            if re.is_null() {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    262,
                    c"re != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<32>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Invalid RE2 regular expression.".as_ptr() as *const [i8; 32],
                ));
            }
        }
        let prog = Regexp::CompileToProg(re, 0);
        {
            rt::temp!(t_3, LogMessageFatal);
            if prog.is_null() {
                ctor_i8_ptr_i32_i8_ptr(
                    t_3.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    264,
                    c"prog != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<24>(
                    LogMessage::InternalStream(t_3.live() as *mut LogMessage),
                    c"RE2 compilation failed!".as_ptr() as *const [i8; 24],
                ));
            }
        }
        Regexp::Decref(re);
        unique_ptr_Prog::new_165(prog)
    }

    pub unsafe fn BuildEntireDFA(this: *mut Self, mut compiled_regexp: unique_ptr_Prog) {
        let _compiled_regexp = rt::guard(&raw mut compiled_regexp);
        // Transition table for the states.
        let mut transition_table = vector_vector_i32::new();
        let _transition_table = rt::guard(&raw mut transition_table);
        // Whether the state is a end state.
        let mut end_vec = vector_bool::new();
        let _end_vec = rt::guard(&raw mut end_vec);
        // Full match has no effect on re2::Prog::BuildEntireDFA.
        let state_n: i32 = {
            rt::temp!(t_1, __Cr_function_fn_6c94f);
            Prog::BuildEntireDFA(compiled_regexp.op_arrow(), Prog::kFirstMatch, {
                __Cr_function_fn_6c94f::__Cr_ctor_Lambda_void_Lambda_647_44e3c(
                    t_1.p(),
                    RegexpDFA_BuildEntireDFA_Lambda_277 {
                        transition_table: &raw mut transition_table,
                        compiled_regexp: &raw mut compiled_regexp,
                        end_vec: &raw mut end_vec,
                    },
                );
                t_1.live()
            })
        };
        vector_State::__Cr_resize_usize_ce266(&raw mut (*this).states_, state_n as usize);
        let kDeadState: i32 = -1;
        // Construct our own DFA graph.
        for i in 0..state_n {
            let transition_vec = vector_vector_i32::op_index(&raw mut transition_table, i as usize);
            let state = vector_State::op_index(&raw mut (*this).states_, i as usize);
            let mut j: i32 = 0;
            while (j.wrapping_add(1) as usize) < vector_i32::size(transition_vec) {
                'next: {
                    // If `transition_vec[bytemap_idx] == state_id` at state `s`, it means
                    // that given a character `c` whose bytemap index is `bytemap_idx`,
                    // `s` will transition into state with id `state_id`. The bytemap index
                    // that equals `bytemap_range()` means the end of the string.

                    let next_state_id = *vector_i32::op_index(transition_vec, j as usize);
                    if next_state_id == kDeadState {
                        break 'next;
                    }
                    for c in 0..256i16 {
                        if j == *Prog::bytemap(compiled_regexp.op_arrow()).offset(c as isize) as i32 {
                            {
                                rt::temp!(t_2, RegexpDFA_State_StateTransition);
                                let v_3 = t_2.p();
                                let t_4: [i16; 1] = [c];
                                vector_i16::__Cr_ctor_T_494ed(
                                    &raw mut (*v_3).chars_to_match,
                                    initializer_list::<i16> { __begin_: &raw const t_4 as *const i16, __size_: 1 },
                                );
                                (*v_3).next_state_id = next_state_id;
                                vector_StateTransition::push_back_StateTransition_ref(
                                    &raw mut (*state).next,
                                    t_2.live(),
                                );
                            }
                        }
                    }
                }
                j = j.wrapping_add(1);
            }
            let final_state_id = *vector_i32::back(transition_vec);
            if final_state_id != kDeadState {
                {
                    rt::temp!(t_5, RegexpDFA_State_StateTransition);
                    let v_6 = t_5.p();
                    let t_7: [i16; 1] = [Self::kEndOfString];
                    vector_i16::__Cr_ctor_T_494ed(
                        &raw mut (*v_6).chars_to_match,
                        initializer_list::<i16> { __begin_: &raw const t_7 as *const i16, __size_: 1 },
                    );
                    (*v_6).next_state_id = final_state_id;
                    vector_StateTransition::push_back_StateTransition_ref(&raw mut (*state).next, t_5.live());
                }
            }
            // Sort State::next so that we can use binary search in matching.
            sort_d893(
                vector_StateTransition::begin(&raw mut (*state).next),
                vector_StateTransition::end(&raw mut (*state).next),
                RegexpDFA_BuildEntireDFA_Lambda_322 { _empty: 0 },
            );
            if vector_bool::op_index(&raw mut end_vec, i as usize).to_bool() {
                (*this).end_state_id_ = i;
            }
            {
                rt::temp!(t_8, LogMessageFatal);
                if !(!vector_bool::op_index(&raw mut end_vec, i as usize).to_bool()
                    || vector_StateTransition::empty(&raw const (*state).next))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_8.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                        326,
                        c"(!end_vec[i] || state.next.empty())".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<42>(
                        LogMessage::InternalStream(t_8.live() as *mut LogMessage),
                        c"An end state must have no outgoing edges!".as_ptr() as *const [i8; 42],
                    ));
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpDFA_BuildEntireDFA_Lambda_277 {
    pub transition_table: *mut vector_vector_i32,
    pub compiled_regexp: *mut unique_ptr_Prog,
    pub end_vec: *mut vector_bool,
}

impl RegexpDFA_BuildEntireDFA_Lambda_277 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut next: *const i32, match_: bool) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if next.is_null() {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    278,
                    c"next != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<312>(LogMessage::op_shl_i8_array_ref::<40>(LogMessage::InternalStream(t_1.live() as *mut LogMessage), c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40]), c"The memory budget for building the state machine (DFA) for the given regular expression has been exhausted. You might try to reduce the number of states by using more specific character classes (e.g., [[:alpha:]] instead of `.`, i.e., any character) in your regular expression, or wait until the issue is fixed.".as_ptr() as *const [i8; 312]));
            }
        }
        vector_vector_i32::__Cr_emplace_back_T_T_1091_f2dd7(
            (*this).transition_table,
            &raw mut next,
            &mut next.offset(Prog::bytemap_range((*(*this).compiled_regexp).op_arrow()) as isize).add(1),
        );
        vector_bool::push_back((*this).end_vec, &raw const match_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpDFA_BuildEntireDFA_Lambda_322 {
    pub _empty: u8,
}

impl RegexpDFA_BuildEntireDFA_Lambda_322 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        a: *const RegexpDFA_State_StateTransition,
        b: *const RegexpDFA_State_StateTransition,
    ) -> bool {
        *vector_i16::front_const(&raw const (*a).chars_to_match)
            < *vector_i16::front_const(&raw const (*b).chars_to_match)
    }
}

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
    pub unsafe fn ComputeEdgeWeights(this: *mut Self) {
        let kProbToSafeNode: f64 = 0.5;
        // A graph to record the predecessor states for every state.
        rt::local!(is_predecessor, vector_vector_bool);
        {
            let t_2 = false;
            rt::temp!(t_1, vector_bool);
            vector_vector_bool::ctor_usize_vector_bool_ref(
                is_predecessor,
                vector_State::size(&raw const (*this).states_),
                {
                    vector_bool::ctor_bool_ref(t_1.p(), vector_State::size(&raw const (*this).states_), &raw const t_2);
                    t_1.live()
                },
            );
        }
        let _is_predecessor = rt::guard(is_predecessor);
        let mut i: i32 = 0;
        while (i as usize) < vector_State::size(&raw const (*this).states_) {
            let range_1 = &raw mut (*vector_State::op_index(&raw mut (*this).states_, i as usize)).next;
            for transition in
                rt::each(vector_StateTransition::begin(range_1).__i_, vector_StateTransition::end(range_1).__i_)
            {
                __bit_reference::<vector_bool>::op_assign(
                    &mut vector_bool::op_index(
                        vector_vector_bool::op_index(is_predecessor, (*transition).next_state_id as usize),
                        i as usize,
                    ),
                    true,
                );
            }
            i = i.wrapping_add(1);
        }
        rt::local!(is_safe_node, vector_bool);
        vector_bool::ctor_bool_ref(is_safe_node, vector_State::size(&raw const (*this).states_), &false);
        let _is_safe_node = rt::guard(is_safe_node);
        // Starting from the end state, BFS to make all the state safe.
        let mut q = queue_i32::new();
        let _q = rt::guard(&raw mut q);
        queue_i32::push_i32_ref(&raw mut q, &raw const (*this).end_state_id_);
        loop {
            'next: {
                let state_id = *queue_i32::__Cr_front_b235f::<128>(&raw mut q);
                queue_i32::__Cr_pop_14023::<128>(&raw mut q);
                if vector_bool::op_index(is_safe_node, state_id as usize).to_bool() {
                    break 'next;
                }
                let mut j: i32 = 0;
                while (j as usize) < vector_State::size(&raw const (*this).states_) {
                    if vector_bool::op_index(
                        vector_vector_bool::op_index(is_predecessor, state_id as usize),
                        j as usize,
                    )
                    .to_bool()
                    {
                        queue_i32::push_i32_ref(&raw mut q, &raw const j);
                    }
                    j = j.wrapping_add(1);
                }
                let state = vector_State::op_index(&raw mut (*this).states_, state_id as usize);
                let mut edge_to_safe_nodes = vector_i32::new();
                let _edge_to_safe_nodes = rt::guard(&raw mut edge_to_safe_nodes);
                let mut edge_to_unsafe_nodes = vector_i32::new();
                let _edge_to_unsafe_nodes = rt::guard(&raw mut edge_to_unsafe_nodes);
                let mut j: i32 = 0;
                while (j as usize) < vector_StateTransition::size(&raw const (*state).next) {
                    if vector_bool::op_index(
                        is_safe_node,
                        (*vector_StateTransition::op_index(&raw mut (*state).next, j as usize)).next_state_id as usize,
                    )
                    .to_bool()
                    {
                        vector_i32::__Cr_push_back_T_7444b(&raw mut edge_to_safe_nodes, j);
                    } else {
                        vector_i32::__Cr_push_back_T_7444b(&raw mut edge_to_unsafe_nodes, j);
                    }
                    j = j.wrapping_add(1);
                }
                {
                    rt::temp!(t_3, LogMessageFatal);
                    if !(state_id == (*this).end_state_id_ || !vector_i32::empty(&raw const edge_to_safe_nodes)) {
                        ctor_i8_ptr_i32_i8_ptr(
                            t_3.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                            363,
                            c"state_id == end_state_id_ || !edge_to_safe_nodes.empty()".as_ptr(),
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<48>(
                            LogMessage::InternalStream(t_3.live() as *mut LogMessage),
                            c"A non-end node must have at least one safe edge".as_ptr() as *const [i8; 48],
                        ));
                    }
                }
                let probability_to_safe_node: f64 =
                    if vector_i32::empty(&raw const edge_to_unsafe_nodes) { 1.0 } else { kProbToSafeNode };
                // Distribute `probability_to_safe_node` evenly to every edge that leads
                // to a safe node. Also distribute 1-`probability_to_safe_node` to the
                // unsafe edges.
                rt::local!(edge_weights, vector_f64);
                vector_f64::__Cr_ctor_usize_748cc(edge_weights, vector_StateTransition::size(&raw const (*state).next));
                let _edge_weights = rt::guard(edge_weights);
                for edge_index in rt::values(
                    vector_i32::begin(&raw mut edge_to_safe_nodes).__i_,
                    vector_i32::end(&raw mut edge_to_safe_nodes).__i_,
                ) {
                    *vector_f64::op_index(edge_weights, edge_index as usize) =
                        probability_to_safe_node / vector_i32::size(&raw const edge_to_safe_nodes) as f64;
                }
                for edge_index in rt::values(
                    vector_i32::begin(&raw mut edge_to_unsafe_nodes).__i_,
                    vector_i32::end(&raw mut edge_to_unsafe_nodes).__i_,
                ) {
                    *vector_f64::op_index(edge_weights, edge_index as usize) =
                        (1.0 - probability_to_safe_node) / vector_i32::size(&raw const edge_to_unsafe_nodes) as f64;
                }
                __bit_reference::<vector_bool>::op_assign(
                    &mut vector_bool::op_index(is_safe_node, state_id as usize),
                    true,
                );
                {
                    rt::temp!(t_4, discrete_distribution);
                    discrete_distribution::ctor___wrap_iter_f64_ptr(
                        t_4.p(),
                        vector_f64::begin(edge_weights),
                        vector_f64::end(edge_weights),
                    );
                    discrete_distribution::op_assign(&raw mut (*state).edge_weight_distribution, t_4.live());
                }
            }
            if queue_i32::__Cr_empty_const_db18b(&raw const q) {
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
    pub unsafe fn CompressStates(this: *mut Self) {
        rt::local!(is_dead_state, vector_bool);
        vector_bool::ctor_bool_ref(is_dead_state, vector_State::size(&raw const (*this).states_), &false);
        let _is_dead_state = rt::guard(is_dead_state);
        // Skip the start state as it should never be compressed.
        let mut i: usize = 1;
        while i < vector_State::size(&raw const (*this).states_) {
            'next: {
                let state = vector_State::op_index(&raw mut (*this).states_, i);
                if vector_StateTransition::size(&raw const (*state).next) != 1 {
                    break 'next;
                }
                let parts = vector_StateTransition::op_index(&raw mut (*state).next, 0)
                    as *const RegexpDFA_State_StateTransition;
                {
                    rt::temp!(t_1, LogMessageFatal);
                    if (*parts).next_state_id as usize == i {
                        ctor_i8_ptr_i32_i8_ptr(
                            t_1.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                            399,
                            c"next_state_id != i".as_ptr(),
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<59>(
                            LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                            c"A self-loop state should have at least two outgoing edges.".as_ptr() as *const [i8; 59],
                        ));
                    }
                }
                let mut j: usize = 0;
                while j < vector_State::size(&raw const (*this).states_) {
                    let range_1 = &raw mut (*vector_State::op_index(&raw mut (*this).states_, j)).next;
                    let mut begin_1 = vector_StateTransition::begin(range_1);
                    let end_1 = vector_StateTransition::end(range_1);
                    while !__Cr_op_eq_T_T_bc68b::<RegexpDFA_State_StateTransition>(begin_1, end_1) {
                        let parts_2 = begin_1.op_deref();
                        if (*parts_2).next_state_id as usize == i {
                            vector_i16::__Cr_insert_T_T_T_542_3e311(
                                &raw mut (*parts_2).chars_to_match,
                                __wrap_iter::<*const i16>::new_T_56(vector_i16::end(
                                    &raw mut (*parts_2).chars_to_match,
                                )),
                                vector_i16::begin_const(&raw const (*parts).chars_to_match),
                                vector_i16::end_const(&raw const (*parts).chars_to_match),
                            );
                            (*parts_2).next_state_id = (*parts).next_state_id;
                        }
                        __wrap_iter::<*mut RegexpDFA_State_StateTransition>::__Cr_op_inc_0be8d(&raw mut begin_1);
                    }
                    j = j.wrapping_add(1);
                }
                __bit_reference::<vector_bool>::op_assign(&mut vector_bool::op_index(is_dead_state, i), true);
            }
            i = i.wrapping_add(1);
        }
        // Remove dead states.
        let mut state_id_map = flat_hash_map_i32_i32_Hash_i32_bb20::absl_new_1afa1();
        let _state_id_map = rt::guard(&raw mut state_id_map);
        let mut live_state_num: i32 = 0;
        let mut i: i32 = 0;
        while (i as usize) < vector_State::size(&raw const (*this).states_) {
            'next: {
                if vector_bool::op_index(is_dead_state, i as usize).to_bool() {
                    break 'next;
                }
                *raw_hash_map_FlatHashMapPolicy_i32_i32::op_index_i32_FlatHashMapPolicy_i32_i32_0(
                    &raw mut state_id_map.base,
                    &raw const i,
                ) = live_state_num;
                if RegexpDFA_State::is_end_state(vector_State::op_index(&raw mut (*this).states_, i as usize)) {
                    (*this).end_state_id_ = live_state_num;
                }
                if live_state_num != i {
                    RegexpDFA_State::op_assign(
                        vector_State::op_index(&raw mut (*this).states_, live_state_num as usize),
                        vector_State::op_index(&raw mut (*this).states_, i as usize),
                    );
                }
                live_state_num = live_state_num.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        vector_State::__Cr_resize_usize_ce266(&raw mut (*this).states_, live_state_num as usize);
        // Fix the indexes in `states`.
        for state in rt::each(
            vector_State::begin(&raw mut (*this).states_).__i_,
            vector_State::end(&raw mut (*this).states_).__i_,
        ) {
            for transition_edge in rt::each(
                vector_StateTransition::begin(&raw mut (*state).next).__i_,
                vector_StateTransition::end(&raw mut (*state).next).__i_,
            ) {
                (*transition_edge).next_state_id =
                    *raw_hash_map_FlatHashMapPolicy_i32_i32::op_index_i32_FlatHashMapPolicy_i32_i32_0(
                        &raw mut state_id_map.base,
                        &raw const (*transition_edge).next_state_id,
                    );
            }
        }
    }
}

/// Represents the deterministic finite automaton (DFA) of a regular expression.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpDFA {
    pub states_: vector_State,
    pub end_state_id_: i32,
}

impl rt::Destroy for RegexpDFA {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegexpDFA) { RegexpDFA::dtor(this) }
}

impl RegexpDFA {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_State::ctor_vector_State_ref(&raw mut (*this).states_, &raw const (*p1).states_);
        (*this).end_state_id_ = (*p1).end_state_id_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_State::__Cr_dtor_202cd(&raw mut (*this).states_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpDFA_State {
    pub next: vector_StateTransition,
    /// The weight represents the probability of an edge being chosen during
    /// random walk. The larger the weight, the higher chance the edge gets
    /// picked. An edge transitioning to a node that is more likely to reach the
    /// end state has larger weight than that doesn't.
    pub edge_weight_distribution: discrete_distribution,
}

impl RegexpDFA_State {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            next: vector_StateTransition::__Cr_new_T_8c437(&raw mut (*p1).next),
            edge_weight_distribution: discrete_distribution::new(&raw mut (*p1).edge_weight_distribution),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).next = vector_StateTransition::new();
        discrete_distribution::ctor(&raw mut (*this).edge_weight_distribution);
    }

    #[inline]
    pub unsafe fn ctor_State_ref(this: *mut Self, p1: *const Self) {
        vector_StateTransition::ctor_vector_StateTransition_ref(&raw mut (*this).next, &raw const (*p1).next);
        discrete_distribution::ctor_discrete_distribution_ref(
            &raw mut (*this).edge_weight_distribution,
            &raw const (*p1).edge_weight_distribution,
        );
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_StateTransition::op_assign_vector_StateTransition_ref(&raw mut (*this).next, &raw mut (*p1).next);
        discrete_distribution::op_assign(
            &raw mut (*this).edge_weight_distribution,
            &raw mut (*p1).edge_weight_distribution,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        discrete_distribution::dtor(&raw mut (*this).edge_weight_distribution);
        vector_StateTransition::__Cr_dtor_ab239(&raw mut (*this).next);
    }

    #[inline]
    pub unsafe fn is_end_state(this: *const Self) -> bool { vector_StateTransition::empty(&raw const (*this).next) }
}

/// The special character `256` (kEndOfString) indicates the end of the input
/// string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpDFA_State_StateTransition {
    pub chars_to_match: vector_i16,
    pub next_state_id: i32,
}

impl rt::Destroy for RegexpDFA_State_StateTransition {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegexpDFA_State_StateTransition) { RegexpDFA_State_StateTransition::dtor(this) }
}

impl RegexpDFA_State_StateTransition {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            chars_to_match: vector_i16::__Cr_new_T_8c437(&raw mut (*p1).chars_to_match),
            next_state_id: (*p1).next_state_id,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_i16::__Cr_ctor_T_b7b0f(&raw mut (*this).chars_to_match, &raw const (*p1).chars_to_match);
        (*this).next_state_id = (*p1).next_state_id;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_i16::__Cr_op_assign_T_3184f(&raw mut (*this).chars_to_match, &raw mut (*p1).chars_to_match);
        (*this).next_state_id = (*p1).next_state_id;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_i16::__Cr_dtor_6810b(&raw mut (*this).chars_to_match); }
}

/// `edge_index` is the index for the outgoing edge in State::next
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpDFA_Edge {
    pub from_state_id: i32,
    pub edge_index: i32,
}

impl RegexpDFA {
    #[inline]
    pub unsafe fn state_count(this: *const Self) -> usize { vector_State::size(&raw const (*this).states_) }

    #[inline]
    pub unsafe fn end_state_id(this: *const Self) -> i32 { (*this).end_state_id_ }

    #[inline]
    pub unsafe fn new() -> Self { Self { states_: vector_State::new(), end_state_id_: 0 } }

    /// We need a special character representing "end of string". This is necessary
    /// to make sure that we have exact matches: i.e., that we always reach end
    /// states with the "end of string".
    pub const kEndOfString: i16 = 256;
}
