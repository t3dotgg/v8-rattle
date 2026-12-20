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
use crate::lib::__bit_reference::__bit_reference_vector_bool_1;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8, string};
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::discrete_distribution::discrete_distribution;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{Bernoulli_BitGenRef_ref, Uniform_i32_BitGenRef_ref};
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::src::copies::lib::__optional::comparison::op_eq_i32_i32_0_optional_i32_ref;
use crate::src::copies::lib::__vector::vector::{vector_f64, vector_i16, vector_i32};
use crate::test_::shared::copies::lib::__vector::vector::vector_vector_i32;
use crate::test_::unittests::copies::lib::__algorithm::lower_bound::lower_bound_7de0;
use crate::test_::unittests::copies::lib::__algorithm::reverse::reverse___wrap_iter_Edge_ptr;
use crate::test_::unittests::copies::lib::__algorithm::sort::sort_d893;
use crate::test_::unittests::copies::lib::__functional::function::__Cr_function_fn_6c94f;
use crate::test_::unittests::copies::lib::__iterator::distance::distance_05cb;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_StateTransition_ptr, __wrap_iter_const_Edge_ptr, __wrap_iter_const_i16_ptr,
    op_eq___wrap_iter_StateTransition_ptr_ref, op_eq___wrap_iter_const_Edge_ptr_ref,
    op_eq___wrap_iter_const_StateTransition_ptr_ref,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::unique_ptr_Prog;
use crate::test_::unittests::copies::lib::__optional::comparison::op_ne_i32_i32_0;
use crate::test_::unittests::copies::lib::__optional::optional::optional_Edge;
use crate::test_::unittests::copies::lib::__vector::vector::{
    vector_Edge, vector_LastEdgeAndCounter, vector_State, vector_StateTransition, vector_optional_i32,
    vector_vector_LastEdgeAndCounter, vector_vector_bool,
};
use crate::test_::unittests::copies::lib::initializer_list::{initializer_list_Edge, initializer_list_i16};
use crate::test_::unittests::copies::lib::queue::queue_i32;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::flat_hash_map::flat_hash_map_i32_i32_Hash_i32_bb20;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_FlatHashMapPolicy_i32_i32;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::{
    StatusOr_string, StatusOr_vector_Edge,
};
use crate::third_party::abseil_cpp::absl::status::status::{InternalError, InvalidArgumentError, Status};
use crate::third_party::re2::src::re2::prog::Prog;
use crate::third_party::re2::src::re2::regexp::{Regexp, RegexpStatus};

impl RegexpDFA {
    pub unsafe fn Create(ret: *mut Self, regexp: string_view) {
        *ret = Self::new();
        let _dfa = rt::guard(ret);
        Self::BuildEntireDFA(ret, Self::CompileRegexp(regexp));
        Self::CompressStates(ret);
        Self::ComputeEdgeWeights(ret);
        _dfa.forget();
    }

    pub unsafe fn GenerateString(ret: *mut string, this: *mut Self, mut prng: BitGenRef) {
        string::ctor(ret);
        let _result = rt::guard(ret);
        let mut state = vector_State::front(&raw mut (*this).states_);
        while !RegexpDFA_State::is_end_state(state) {
            // Pick a random next state by weight.
            let rand_index =
                discrete_distribution::call_BitGenRef(&raw mut (*state).edge_weight_distribution, &raw mut prng);
            let parts: *const RegexpDFA_State_StateTransition =
                vector_StateTransition::op_index(&raw mut (*state).next, rand_index as usize);
            string::insert___wrap_iter_const_i16_ptr_0(
                ret,
                __wrap_iter_const_i8_ptr::new_i8_ptr_0(string::end(ret)),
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
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_59(
                            LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                            c"The last character leading to the end state should be EOS!".as_ptr() as *const [i8; 59],
                        ));
                    }
                }
                string::pop_back(ret);
                break;
            }
        }
        _result.forget();
    }

    pub unsafe fn FindPath(
        ret: *mut vector_Edge,
        this: *mut Self,
        from_state_id: i32,
        to_state_ids: *const vector_optional_i32,
        mut prng: BitGenRef,
    ) {
        *ret = vector_Edge::new();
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
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_43(
                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                    c"Cannot start a DFA path from an end state!".as_ptr() as *const [i8; 43],
                ));
            }
        }
        loop {
            // Pick a random next state.
            let offset =
                discrete_distribution::call_BitGenRef(&raw mut (*cur_state).edge_weight_distribution, &raw mut prng);
            vector_Edge::__Cr_push_back_Edge_ref_637d6(
                ret,
                &mut RegexpDFA_Edge { from_state_id: cur_state_id, edge_index: offset },
            );
            let parts: *const RegexpDFA_State_StateTransition =
                vector_StateTransition::op_index(&raw mut (*cur_state).next, offset as usize);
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
                    .__Cr_has_value_const_aec2f()
            {
                vector_Edge::__Cr_push_back_Edge_ref_637d6(
                    ret,
                    &mut RegexpDFA_Edge { from_state_id: cur_state_id, edge_index: -1 },
                );
                break;
            }
        }
        _path.forget();
    }

    pub unsafe fn FindPathWithinLengthDFS(
        ret: *mut vector_Edge,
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
        let mut last_edges_and_counters = rt::room!(vector_vector_LastEdgeAndCounter);
        {
            rt::temp!(t_1, vector_LastEdgeAndCounter);
            vector_vector_LastEdgeAndCounter::ctor(
                &raw mut last_edges_and_counters,
                vector_State::size(&raw const (*this).states_),
                {
                    vector_LastEdgeAndCounter::ctor(t_1.p(), length.wrapping_add(1) as usize);
                    t_1.live()
                },
            );
        }
        let _last_edges_and_counters = rt::guard(&raw mut last_edges_and_counters);
        // Randomness for DFS. Instead of always starting to explore from edge index
        // 0, we start with a different random offset for each state.
        let mut rand_edge_offsets = vector_i32::new();
        let _rand_edge_offsets = rt::guard(&raw mut rand_edge_offsets);
        vector_i32::reserve(&raw mut rand_edge_offsets, vector_State::size(&raw const (*this).states_));
        for state in rt::each(
            vector_State::begin(&raw mut (*this).states_).__i_,
            vector_State::end(&raw mut (*this).states_).__i_,
        ) {
            vector_i32::__Cr_push_back_i32_ref_f0add(
                &raw mut rand_edge_offsets,
                &mut Uniform_i32_BitGenRef_ref(
                    &raw mut prng,
                    0,
                    vector_StateTransition::size(&raw const (*state).next) as i32,
                ),
            );
        }
        let mut stack = rt::room!(vector_Edge);
        vector_Edge::ctor_initializer_list_Edge(
            &raw mut stack,
            initializer_list_Edge {
                __begin_: &[RegexpDFA_Edge { from_state_id, edge_index: 0 }] as *const [RegexpDFA_Edge; 1]
                    as *const RegexpDFA_Edge,
                __size_: 1,
            },
        );
        let _stack = rt::guard(&raw mut stack);
        loop {
            'next: {
                let parts = *vector_Edge::back(&raw mut stack);
                if parts.edge_index as usize
                    == vector_StateTransition::size(
                        &raw const (*vector_State::op_index(&raw mut (*this).states_, parts.from_state_id as usize))
                            .next,
                    )
                {
                    vector_Edge::pop_back(&raw mut stack);
                    break 'next;
                }
                let p_2 = &raw mut (*vector_Edge::back(&raw mut stack)).edge_index;
                *p_2 = (*p_2).wrapping_add(1);
                let current_path_length = vector_Edge::size(&raw const stack) as i32;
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
                    vector_vector_LastEdgeAndCounter::op_index(
                        &raw mut last_edges_and_counters,
                        next_state_id as usize,
                    ),
                    current_path_length as usize,
                ))
                .counter;
                *p_3 = (*p_3).wrapping_add(1);
                let n_path_of_current_length: i32 = *p_3;
                // Reservoir Sampling.
                if Bernoulli_BitGenRef_ref(&raw mut prng, 1.0 / n_path_of_current_length as f64) {
                    optional_Edge::op_assign_Edge_0(
                        &raw mut (*vector_LastEdgeAndCounter::op_index(
                            vector_vector_LastEdgeAndCounter::op_index(
                                &raw mut last_edges_and_counters,
                                next_state_id as usize,
                            ),
                            current_path_length as usize,
                        ))
                        .edge,
                        RegexpDFA_Edge { from_state_id: parts.from_state_id, edge_index: real_edge_index },
                    );
                }
                if n_path_of_current_length == 1 && current_path_length != length {
                    vector_Edge::__Cr_push_back_Edge_ref_637d6(
                        &raw mut stack,
                        &mut RegexpDFA_Edge { from_state_id: next_state_id, edge_index: 0 },
                    );
                }
            }
            if vector_Edge::empty(&raw const stack) {
                break;
            }
        }
        let mut candidate_lens = vector_i32::new();
        let _candidate_lens = rt::guard(&raw mut candidate_lens);
        let mut len: i32 = 1;
        while len <= length {
            if (*vector_LastEdgeAndCounter::op_index(
                vector_vector_LastEdgeAndCounter::op_index(&raw mut last_edges_and_counters, to_state_id as usize),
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
                vector_i32::__Cr_push_back_i32_ref_d2721(&raw mut candidate_lens, &raw const len);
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
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_20(
                    LogMessage::InternalStream(t_4.live() as *mut LogMessage),
                    c"Cannot find a path!".as_ptr() as *const [i8; 20],
                ));
            }
        }
        let mut state_id = to_state_id;
        *ret = vector_Edge::new();
        let _result = rt::guard(ret);
        let mut len = *vector_i32::op_index(
            &raw mut candidate_lens,
            Uniform_i32_BitGenRef_ref(&raw mut prng, 0, vector_i32::size(&raw const candidate_lens) as i32) as usize,
        );
        while len > 0 {
            vector_Edge::__Cr_push_back_Edge_ref_e7e10(
                ret,
                optional_Edge::op_deref(
                    &raw mut (*vector_LastEdgeAndCounter::op_index(
                        vector_vector_LastEdgeAndCounter::op_index(&raw mut last_edges_and_counters, state_id as usize),
                        len as usize,
                    ))
                    .edge,
                ),
            );
            state_id = (*vector_Edge::back(ret)).from_state_id;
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
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_35(
                    LogMessage::InternalStream(t_5.live() as *mut LogMessage),
                    c"Cannot find a path from from_state".as_ptr() as *const [i8; 35],
                ));
            }
        }
        reverse___wrap_iter_Edge_ptr(vector_Edge::begin(ret), vector_Edge::end(ret));
        _result.forget();
    }
}

// Each state maintains an edge and a counter for each possible length. The
// edge is the last edge in the path from `from_state` to the state and can
// be used to reconstruct the path. And the counter is the number of paths
// to the state, which can be used for reservoir sampling.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    pub edge: optional_Edge,
    pub counter: i32,
}

impl RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    #[inline]
    pub unsafe fn new() -> Self { Self { edge: optional_Edge::new(), counter: 0 } }
}

impl RegexpDFA {
    pub unsafe fn StringToPath(ret: *mut StatusOr_vector_Edge, this: *const Self, s: string_view) {
        let mut path = vector_Edge::new();
        let _path = rt::guard(&raw mut path);
        let mut state_id: i32 = 0;
        let mut characters = vector_i16::new();
        let _characters = rt::guard(&raw mut characters);
        vector_i16::reserve(&raw mut characters, s.__Cr_size_const_ed89c());
        for c in rt::values(s.__Cr_begin_const_61e5c().__i_, s.__Cr_end_const_25be7().__i_) {
            vector_i16::__Cr_push_back_i16_ref_babb7(&raw mut characters, &mut (c as u8 as i16));
        }
        vector_i16::__Cr_push_back_i16_ref_1b635(&raw mut characters, RegexpDFA_kEndOfString_.p());
        let mut cur_index: usize = 0;
        while cur_index < vector_i16::size(&raw const characters) {
            let mut edge_index = Self::NextState(
                this,
                vector_State::op_index_const(&raw const (*this).states_, state_id as usize),
                &raw const characters,
                &raw mut cur_index,
            );
            if !edge_index.base.base.base.base.base.__Cr_has_value_const_aec2f() {
                {
                    rt::temp!(t_1, Status);
                    InternalError(
                        t_1.p(),
                        string_view { __data_: c"Error while matching a string with a DFA.".as_ptr(), __size_: 41 },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            178,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                        ),
                    );
                    StatusOr_vector_Edge::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            vector_Edge::__Cr_push_back_Edge_ref_637d6(
                &raw mut path,
                &mut RegexpDFA_Edge {
                    from_state_id: state_id,
                    edge_index: *optional_i32::__Cr_op_deref_ddeea(&raw mut edge_index),
                },
            );
            state_id = (*vector_StateTransition::op_index_const(
                &raw const (*vector_State::op_index_const(&raw const (*this).states_, state_id as usize)).next,
                *optional_i32::__Cr_op_deref_ddeea(&raw mut edge_index) as usize,
            ))
            .next_state_id;
        }
        if !RegexpDFA_State::is_end_state(vector_State::op_index_const(&raw const (*this).states_, state_id as usize)) {
            {
                rt::temp!(t_2, Status);
                InvalidArgumentError(
                    t_2.p(),
                    string_view {
                        __data_: c"Didn't reach an end state while matching a string with a DFA.".as_ptr(),
                        __size_: 61,
                    },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        184,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    ),
                );
                StatusOr_vector_Edge::ctor_Status_0(ret, t_2.live());
            }
            return;
        }
        if cur_index != vector_i16::size(&raw const characters) || vector_Edge::empty(&raw const path) {
            {
                rt::temp!(t_3, Status);
                InternalError(
                    t_3.p(),
                    string_view {
                        __data_: c"Impossible case while matching a string with a DFA!".as_ptr(),
                        __size_: 51,
                    },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        188,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    ),
                );
                StatusOr_vector_Edge::ctor_Status_0(ret, t_3.live());
            }
            return;
        }
        StatusOr_vector_Edge::ctor_vector_Edge_0(ret, &raw mut path);
    }

    pub unsafe fn PathToString(ret: *mut StatusOr_string, this: *const Self, path: *const vector_Edge) {
        let mut result = rt::room!(string);
        string::ctor(&raw mut result);
        let _result = rt::guard(&raw mut result);
        let mut next_state_id = optional_i32::__Cr_new_c1160();
        let mut begin_1 = vector_Edge::begin_const(path);
        let end_1 = vector_Edge::end_const(path);
        while !op_eq___wrap_iter_const_Edge_ptr_ref(begin_1, end_1) {
            let parts: *const RegexpDFA_Edge = begin_1.op_deref();
            if (*parts).from_state_id as usize >= vector_State::size(&raw const (*this).states_)
                || (*parts).edge_index as usize
                    >= vector_StateTransition::size(
                        &raw const (*vector_State::op_index_const(
                            &raw const (*this).states_,
                            (*parts).from_state_id as usize,
                        ))
                        .next,
                    )
                || (next_state_id.base.base.base.base.base.__Cr_has_value_const_aec2f()
                    && op_ne_i32_i32_0(&raw const next_state_id, &raw const (*parts).from_state_id))
            {
                {
                    rt::temp!(t_1, Status);
                    InvalidArgumentError(
                        t_1.p(),
                        string_view { __data_: c"Invalid DFA path.".as_ptr(), __size_: 17 },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            202,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                        ),
                    );
                    StatusOr_string::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            let transition: *const RegexpDFA_State_StateTransition = vector_StateTransition::op_index_const(
                &raw const (*vector_State::op_index_const(&raw const (*this).states_, (*parts).from_state_id as usize))
                    .next,
                (*parts).edge_index as usize,
            );
            next_state_id = optional_i32::__Cr_new_i32_ref_0_i32_ref_389_7ad88((*transition).next_state_id);
            let fragment: *const vector_i16 = &raw const (*transition).chars_to_match;
            string::insert___wrap_iter_const_i16_ptr_0(
                &raw mut result,
                __wrap_iter_const_i8_ptr::new_i8_ptr_0(string::end(&raw mut result)),
                vector_i16::begin_const(fragment),
                vector_i16::end_const(fragment),
            );
            if op_eq_i32_i32_0_optional_i32_ref(&raw const next_state_id, &raw const (*this).end_state_id_) {
                {
                    rt::temp!(t_2, LogMessageFatal);
                    if *vector_i16::back_const(fragment) != Self::kEndOfString {
                        ctor_i8_ptr_i32_i8_ptr(
                            t_2.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                            210,
                            c"fragment.back() == kEndOfString".as_ptr(),
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_59(
                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                            c"The last character leading to the end state should be EOS!".as_ptr() as *const [i8; 59],
                        ));
                    }
                }
                string::pop_back(&raw mut result);
            }
            __wrap_iter_const_Edge_ptr::op_inc(&raw mut begin_1);
        }
        if op_ne_i32_i32_0(&raw const next_state_id, &raw const (*this).end_state_id_) {
            {
                rt::temp!(t_3, Status);
                InternalError(
                    t_3.p(),
                    string_view { __data_: c"DFA path doesn't end in the end state.".as_ptr(), __size_: 38 },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        216,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    ),
                );
                StatusOr_string::ctor_Status_0(ret, t_3.live());
            }
            return;
        }
        StatusOr_string::ctor_string_0(ret, &raw mut result);
    }

    pub unsafe fn NextState(
        this: *const Self,
        cur_state: *const RegexpDFA_State,
        input_chars: *const vector_i16,
        cur_index: *mut usize,
    ) -> optional_i32 {
        let iter = lower_bound_7de0(
            vector_StateTransition::begin_const(&raw const (*cur_state).next),
            vector_StateTransition::end_const(&raw const (*cur_state).next),
            input_chars,
            RegexpDFA_NextState_Lambda { cur_index: *cur_index },
        );
        let a_2 = vector_StateTransition::end_const(&raw const (*cur_state).next);
        if op_eq___wrap_iter_const_StateTransition_ptr_ref(iter, a_2)
            || vector_i16::size(&raw const (*iter.op_arrow()).chars_to_match)
                > vector_i16::size(input_chars).wrapping_sub(*cur_index)
        {
            return optional_i32::__Cr_new_nullopt_t_c84d6(nullopt);
        }
        for i in 0..vector_i16::size(&raw const (*iter.op_arrow()).chars_to_match) {
            if *vector_i16::op_index_const(&raw const (*iter.op_arrow()).chars_to_match, i)
                != *vector_i16::op_index_const(input_chars, (*cur_index).wrapping_add(i))
            {
                return optional_i32::__Cr_new_nullopt_t_c84d6(nullopt);
            }
        }
        *cur_index = (*cur_index).wrapping_add(vector_i16::size(&raw const (*iter.op_arrow()).chars_to_match));
        optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(distance_05cb(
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
        let compare_size: usize = vector_i16::size(&raw const (*transition).chars_to_match)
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
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_20(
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
    pub unsafe fn CompileRegexp(regexp: string_view) -> unique_ptr_Prog {
        // Build the RegexpDFA for only full match.
        let mut full_text_regexp = rt::room!(string);
        string::ctor_string_view_0(&raw mut full_text_regexp, regexp, rt::zeroed!(allocator_i8));
        let _full_text_regexp = rt::guard(&raw mut full_text_regexp);
        if regexp.__Cr_empty_const_13357() || *regexp.__Cr_op_index_usize_const_fff00(0) as u8 != b'^' {
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"^".as_ptr(), &raw const full_text_regexp);
                string::__Cr_op_assign_string_ref_7549b(&raw mut full_text_regexp, t_1.live())
            };
        }
        if *string::back(&raw mut full_text_regexp) as u8 != b'$' {
            string::op_add_assign_i8_ptr(&raw mut full_text_regexp, c"$".as_ptr());
        }
        let re = Regexp::Parse(
            string::to_string_view(&raw const full_text_regexp),
            Regexp::LikePerl,
            std::ptr::null_mut::<RegexpStatus>(),
        );
        {
            rt::temp!(t_2, LogMessageFatal);
            if re.is_null() {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    262,
                    c"re != nullptr".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_32(
                    LogMessage::op_shl_40(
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
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_24(
                    LogMessage::InternalStream(t_3.live() as *mut LogMessage),
                    c"RE2 compilation failed!".as_ptr() as *const [i8; 24],
                ));
            }
        }
        Regexp::Decref(re);
        unique_ptr_Prog::new_default_delete_Prog_0_Prog_ptr(prog)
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
            rt::large_temp!(t_1, __Cr_function_fn_6c94f);
            Prog::BuildEntireDFA(compiled_regexp.op_arrow(), Prog::kFirstMatch, {
                __Cr_function_fn_6c94f::ctor_Lambda_void(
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
        vector_State::resize(&raw mut (*this).states_, state_n as usize);
        let kDeadState: i32 = -1;
        // Construct our own DFA graph.
        for i in 0..state_n {
            let transition_vec: *mut vector_i32 = vector_vector_i32::op_index(&raw mut transition_table, i as usize);
            let state: *mut RegexpDFA_State = vector_State::op_index(&raw mut (*this).states_, i as usize);
            let mut j: i32 = 0;
            while (j.wrapping_add(1) as usize) < vector_i32::size(transition_vec) {
                'next: {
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
                                vector_i16::ctor_initializer_list_i16(
                                    &raw mut (*v_3).chars_to_match,
                                    initializer_list_i16 { __begin_: &raw const t_4 as *const i16, __size_: 1 },
                                );
                                (*v_3).next_state_id = next_state_id;
                                vector_StateTransition::push_back(&raw mut (*state).next, t_2.live());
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
                    vector_i16::ctor_initializer_list_i16(
                        &raw mut (*v_6).chars_to_match,
                        initializer_list_i16 { __begin_: &raw const t_7 as *const i16, __size_: 1 },
                    );
                    (*v_6).next_state_id = final_state_id;
                    vector_StateTransition::push_back(&raw mut (*state).next, t_5.live());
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
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_42(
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
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_312(LogMessage::op_shl_40(LogMessage::InternalStream(t_1.live() as *mut LogMessage), c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40]), c"The memory budget for building the state machine (DFA) for the given regular expression has been exhausted. You might try to reduce the number of states by using more specific character classes (e.g., [[:alpha:]] instead of `.`, i.e., any character) in your regular expression, or wait until the issue is fixed.".as_ptr() as *const [i8; 312]));
            }
        }
        vector_vector_i32::emplace_back_i32_ptr_ref_const_i32_ptr(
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
        *vector_i16::front(&raw const (*a).chars_to_match) < *vector_i16::front(&raw const (*b).chars_to_match)
    }
}

impl RegexpDFA {
    pub unsafe fn ComputeEdgeWeights(this: *mut Self) {
        let kProbToSafeNode: f64 = 0.5;
        // A graph to record the predecessor states for every state.
        let mut is_predecessor = rt::room!(vector_vector_bool);
        {
            let t_2: bool = false;
            rt::temp!(t_1, vector_bool);
            vector_vector_bool::ctor(&raw mut is_predecessor, vector_State::size(&raw const (*this).states_), {
                vector_bool::ctor_bool_ref(t_1.p(), vector_State::size(&raw const (*this).states_), &raw const t_2);
                t_1.live()
            });
        }
        let _is_predecessor = rt::guard(&raw mut is_predecessor);
        let mut i: i32 = 0;
        while (i as usize) < vector_State::size(&raw const (*this).states_) {
            let range_1: *mut vector_StateTransition =
                &raw mut (*vector_State::op_index(&raw mut (*this).states_, i as usize)).next;
            for transition in
                rt::each(vector_StateTransition::begin(range_1).__i_, vector_StateTransition::end(range_1).__i_)
            {
                __bit_reference_vector_bool_1::op_assign(
                    &mut vector_bool::op_index(
                        vector_vector_bool::op_index(&raw mut is_predecessor, (*transition).next_state_id as usize),
                        i as usize,
                    ),
                    true,
                );
            }
            i = i.wrapping_add(1);
        }
        let mut is_safe_node = rt::room!(vector_bool);
        vector_bool::ctor_bool_ref(&raw mut is_safe_node, vector_State::size(&raw const (*this).states_), &false);
        let _is_safe_node = rt::guard(&raw mut is_safe_node);
        // Starting from the end state, BFS to make all the state safe.
        let mut q = queue_i32::new();
        let _q = rt::guard(&raw mut q);
        queue_i32::push(&raw mut q, &raw const (*this).end_state_id_);
        loop {
            'next: {
                let state_id = *queue_i32::front(&raw mut q);
                queue_i32::pop(&raw mut q);
                if vector_bool::op_index(&raw mut is_safe_node, state_id as usize).to_bool() {
                    break 'next;
                }
                let mut j: i32 = 0;
                while (j as usize) < vector_State::size(&raw const (*this).states_) {
                    if vector_bool::op_index(
                        vector_vector_bool::op_index(&raw mut is_predecessor, state_id as usize),
                        j as usize,
                    )
                    .to_bool()
                    {
                        queue_i32::push(&raw mut q, &raw const j);
                    }
                    j = j.wrapping_add(1);
                }
                let state: *mut RegexpDFA_State = vector_State::op_index(&raw mut (*this).states_, state_id as usize);
                let mut edge_to_safe_nodes = vector_i32::new();
                let _edge_to_safe_nodes = rt::guard(&raw mut edge_to_safe_nodes);
                let mut edge_to_unsafe_nodes = vector_i32::new();
                let _edge_to_unsafe_nodes = rt::guard(&raw mut edge_to_unsafe_nodes);
                let mut j: i32 = 0;
                while (j as usize) < vector_StateTransition::size(&raw const (*state).next) {
                    if vector_bool::op_index(
                        &raw mut is_safe_node,
                        (*vector_StateTransition::op_index(&raw mut (*state).next, j as usize)).next_state_id as usize,
                    )
                    .to_bool()
                    {
                        vector_i32::__Cr_push_back_i32_ref_d2721(&raw mut edge_to_safe_nodes, &raw const j);
                    } else {
                        vector_i32::__Cr_push_back_i32_ref_d2721(&raw mut edge_to_unsafe_nodes, &raw const j);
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
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_48(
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
                let mut edge_weights = rt::room!(vector_f64);
                vector_f64::ctor(&raw mut edge_weights, vector_StateTransition::size(&raw const (*state).next));
                let _edge_weights = rt::guard(&raw mut edge_weights);
                for edge_index in rt::values(
                    vector_i32::begin(&raw mut edge_to_safe_nodes).__i_,
                    vector_i32::end(&raw mut edge_to_safe_nodes).__i_,
                ) {
                    *vector_f64::op_index(&raw mut edge_weights, edge_index as usize) =
                        probability_to_safe_node / vector_i32::size(&raw const edge_to_safe_nodes) as f64;
                }
                for edge_index in rt::values(
                    vector_i32::begin(&raw mut edge_to_unsafe_nodes).__i_,
                    vector_i32::end(&raw mut edge_to_unsafe_nodes).__i_,
                ) {
                    *vector_f64::op_index(&raw mut edge_weights, edge_index as usize) =
                        (1.0 - probability_to_safe_node) / vector_i32::size(&raw const edge_to_unsafe_nodes) as f64;
                }
                __bit_reference_vector_bool_1::op_assign(
                    &mut vector_bool::op_index(&raw mut is_safe_node, state_id as usize),
                    true,
                );
                {
                    rt::temp!(t_4, discrete_distribution);
                    discrete_distribution::ctor___wrap_iter_f64_ptr(
                        t_4.p(),
                        vector_f64::begin(&raw mut edge_weights),
                        vector_f64::end(&raw mut edge_weights),
                    );
                    discrete_distribution::op_assign(&raw mut (*state).edge_weight_distribution, t_4.live())
                };
            }
            if queue_i32::empty(&raw const q) {
                break;
            }
        }
    }

    // Compress a state if the state has only one outgoing state. For example, if we
    // have S0-(a)->S1-(b)->S2, then we can compress S1 to S0 and get S0-(ab)->S2.
    // We do so by setting S0's outgoing edge to S2 and append S1's matching
    // characters to S0's edge.
    pub unsafe fn CompressStates(this: *mut Self) {
        let mut is_dead_state = rt::room!(vector_bool);
        vector_bool::ctor_bool_ref(&raw mut is_dead_state, vector_State::size(&raw const (*this).states_), &false);
        let _is_dead_state = rt::guard(&raw mut is_dead_state);
        // Skip the start state as it should never be compressed.
        let mut i: usize = 1;
        while i < vector_State::size(&raw const (*this).states_) {
            'next: {
                let state: *mut RegexpDFA_State = vector_State::op_index(&raw mut (*this).states_, i);
                if vector_StateTransition::size(&raw const (*state).next) != 1 {
                    break 'next;
                }
                let parts: *const RegexpDFA_State_StateTransition =
                    vector_StateTransition::op_index(&raw mut (*state).next, 0);
                {
                    rt::temp!(t_1, LogMessageFatal);
                    if (*parts).next_state_id as usize == i {
                        ctor_i8_ptr_i32_i8_ptr(
                            t_1.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                            399,
                            c"next_state_id != i".as_ptr(),
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_59(
                            LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                            c"A self-loop state should have at least two outgoing edges.".as_ptr() as *const [i8; 59],
                        ));
                    }
                }
                let mut j: usize = 0;
                while j < vector_State::size(&raw const (*this).states_) {
                    let range_1: *mut vector_StateTransition =
                        &raw mut (*vector_State::op_index(&raw mut (*this).states_, j)).next;
                    let mut begin_1 = vector_StateTransition::begin(range_1);
                    let end_1 = vector_StateTransition::end(range_1);
                    while !op_eq___wrap_iter_StateTransition_ptr_ref(begin_1, end_1) {
                        let parts_2: *mut RegexpDFA_State_StateTransition = begin_1.op_deref();
                        if (*parts_2).next_state_id as usize == i {
                            vector_i16::insert___wrap_iter_const_i16_ptr_0(
                                &raw mut (*parts_2).chars_to_match,
                                __wrap_iter_const_i16_ptr::new_i16_ptr_0(vector_i16::end(
                                    &raw mut (*parts_2).chars_to_match,
                                )),
                                vector_i16::begin_const(&raw const (*parts).chars_to_match),
                                vector_i16::end_const(&raw const (*parts).chars_to_match),
                            );
                            (*parts_2).next_state_id = (*parts).next_state_id;
                        }
                        __wrap_iter_StateTransition_ptr::op_inc(&raw mut begin_1);
                    }
                    j = j.wrapping_add(1);
                }
                __bit_reference_vector_bool_1::op_assign(&mut vector_bool::op_index(&raw mut is_dead_state, i), true);
            }
            i = i.wrapping_add(1);
        }
        // Remove dead states.
        let mut state_id_map = flat_hash_map_i32_i32_Hash_i32_bb20::new();
        let _state_id_map = rt::guard(&raw mut state_id_map);
        let mut live_state_num: i32 = 0;
        let mut i: i32 = 0;
        while (i as usize) < vector_State::size(&raw const (*this).states_) {
            'next: {
                if vector_bool::op_index(&raw mut is_dead_state, i as usize).to_bool() {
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
        vector_State::resize(&raw mut (*this).states_, live_state_num as usize);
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

// Represents the deterministic finite automaton (DFA) of a regular expression.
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
        vector_State::ctor(&raw mut (*this).states_, &raw const (*p1).states_);
        (*this).end_state_id_ = (*p1).end_state_id_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_State::dtor(&raw mut (*this).states_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpDFA_State {
    pub next: vector_StateTransition,
    // The weight represents the probability of an edge being chosen during
    // random walk. The larger the weight, the higher chance the edge gets
    // picked. An edge transitioning to a node that is more likely to reach the
    // end state has larger weight than that doesn't.
    pub edge_weight_distribution: discrete_distribution,
}

impl RegexpDFA_State {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            next: vector_StateTransition::new_vector_StateTransition_ref(&raw mut (*p1).next),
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
        vector_StateTransition::ctor(&raw mut (*this).next, &raw const (*p1).next);
        discrete_distribution::ctor_discrete_distribution_ref(
            &raw mut (*this).edge_weight_distribution,
            &raw const (*p1).edge_weight_distribution,
        );
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_StateTransition::op_assign(&raw mut (*this).next, &raw mut (*p1).next);
        discrete_distribution::op_assign(
            &raw mut (*this).edge_weight_distribution,
            &raw mut (*p1).edge_weight_distribution,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        discrete_distribution::dtor(&raw mut (*this).edge_weight_distribution);
        vector_StateTransition::dtor(&raw mut (*this).next);
    }

    #[inline]
    pub unsafe fn is_end_state(this: *const Self) -> bool { vector_StateTransition::empty(&raw const (*this).next) }
}

// The special character `256` (kEndOfString) indicates the end of the input
// string.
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
            chars_to_match: vector_i16::new_vector_i16_ref(&raw mut (*p1).chars_to_match),
            next_state_id: (*p1).next_state_id,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_i16::ctor(&raw mut (*this).chars_to_match, &raw const (*p1).chars_to_match);
        (*this).next_state_id = (*p1).next_state_id;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_i16::op_assign(&raw mut (*this).chars_to_match, &raw mut (*p1).chars_to_match);
        (*this).next_state_id = (*p1).next_state_id;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_i16::dtor(&raw mut (*this).chars_to_match); }
}

// `edge_index` is the index for the outgoing edge in State::next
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

    // We need a special character representing "end of string". This is necessary
    // to make sure that we have exact matches: i.e., that we always reach end
    // states with the "end of string".
    pub const kEndOfString: i16 = 256;
}

pub static RegexpDFA_kEndOfString_: rt::Const<i16> = rt::Const::new(RegexpDFA::kEndOfString);
