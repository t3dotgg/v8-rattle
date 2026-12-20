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

use crate::imports::{StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref, ctor_i8_ptr_i32_i8_ptr};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{
    Bernoulli_BitGenRef_ref, Uniform_usize_BitGenRef_ref, Uniform_void_BitGenRef_ref_u32_usize,
};
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::test_::shared::copies::lib::__vector::vector::vector_vector_i32;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::__wrap_iter_const_Edge_ptr;
use crate::test_::unittests::copies::lib::__optional::optional::{optional_Span_const_IRObject, optional_vector_Edge};
use crate::test_::unittests::copies::lib::__vector::vector::{vector_Edge, vector_IRObject, vector_optional_i32};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    OperatorBase_string, OperatorBase_vector_Edge,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::{
    StatusOr_string, StatusOr_vector_Edge,
};
use crate::third_party::abseil_cpp::absl::status::status::{OkStatus, Status};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBase_InRegexpImpl_string_vector_Edge;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{RegexpDFA, RegexpDFA_Edge};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::Prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::StringPrinter;

impl InRegexpImpl {
    pub unsafe fn ctor(this: *mut Self, regex_str: string_view) {
        *(this as *mut DomainBase_InRegexpImpl_string_vector_Edge) = DomainBase_InRegexpImpl_string_vector_Edge::new();
        string::ctor_string_view_0(&raw mut (*this).regex_str_, regex_str, rt::zeroed!(allocator_i8));
        RegexpDFA::Create(&raw mut (*this).dfa_, string::to_string_view(&raw const (*this).regex_str_));
    }

    pub unsafe fn Init(ret: *mut vector_Edge, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_vector_Edge);
            DomainBase_InRegexpImpl_string_vector_Edge::MaybeGetRandomSeed(
                &raw mut seed,
                this as *mut DomainBase_InRegexpImpl_string_vector_Edge,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_vector_Edge::to_bool(&raw const seed) {
                vector_Edge::ctor(ret, optional_vector_Edge::__Cr_op_deref_c4609(&raw mut seed));
                return;
            }
        }
        let mut path = rt::room!(StatusOr_vector_Edge);
        {
            rt::temp!(t_1, string);
            RegexpDFA::GenerateString(t_1.p(), &raw mut (*this).dfa_, prng);
            RegexpDFA::StringToPath(&raw mut path, &raw const (*this).dfa_, string::to_string_view(t_1.live()));
        }
        let _path = rt::guard(&raw mut path);
        {
            rt::temp!(t_2, LogMessageFatal);
            if !StatusOr_vector_Edge::ok(&raw const path) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_regexp_impl.cc".as_ptr(),
                    48,
                    c"path.ok()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_33(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Init should generate valid paths".as_ptr() as *const [i8; 33],
                ));
            }
        }
        vector_Edge::ctor(ret, OperatorBase_vector_Edge::op_deref(&raw mut path as *mut OperatorBase_vector_Edge));
    }

    pub unsafe fn Mutate(
        this: *mut Self,
        path: *mut vector_Edge,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if only_shrink {
            // Fast path to remove loop.
            if Bernoulli_BitGenRef_ref(&raw mut prng, 0.5) {
                if Self::ShrinkByRemoveLoop(this, prng, path) {
                    return;
                }
            }
            if Self::ShrinkByFindShorterSubPath(this, prng, path) {
                return;
            }
            return;
        }
        let rand_offset = Uniform_void_BitGenRef_ref_u32_usize(&raw mut prng, 0, vector_Edge::size(path));
        // Maps states to the path index of their first appearance. We want the
        // mutation to be minimal, so if a state appears multiple times in the path,
        // we only keep the index of its first appearance.
        let mut sink_states_first_appearance = rt::room!(vector_optional_i32);
        vector_optional_i32::ctor(
            &raw mut sink_states_first_appearance,
            RegexpDFA::state_count(&raw const (*this).dfa_),
        );
        let _sink_states_first_appearance = rt::guard(&raw mut sink_states_first_appearance);
        let mut i = rand_offset;
        while i < vector_Edge::size(path) {
            'next: {
                let state_id = (*vector_Edge::op_index(path, i)).from_state_id;
                if (*vector_optional_i32::op_index(&raw mut sink_states_first_appearance, state_id as usize))
                    .base
                    .base
                    .base
                    .base
                    .base
                    .__Cr_has_value_const_aec2f()
                {
                    break 'next;
                }
                optional_i32::op_assign_usize_ref_0(
                    vector_optional_i32::op_index(&raw mut sink_states_first_appearance, state_id as usize),
                    i,
                );
            }
            i = i.wrapping_add(1);
        }
        let mut new_subpath = rt::room!(vector_Edge);
        RegexpDFA::FindPath(
            &raw mut new_subpath,
            &raw mut (*this).dfa_,
            (*vector_Edge::op_index(path, rand_offset)).from_state_id,
            &raw const sink_states_first_appearance,
            prng,
        );
        let _new_subpath = rt::guard(&raw mut new_subpath);
        let to_state_id = (*vector_Edge::back(&raw mut new_subpath)).from_state_id;
        vector_Edge::pop_back(&raw mut new_subpath);
        let mut new_path = vector_Edge::new();
        let _new_path = rt::guard(&raw mut new_path);
        for i in 0..rand_offset {
            vector_Edge::__Cr_push_back_Edge_ref_e7e10(&raw mut new_path, vector_Edge::op_index(path, i));
        }
        let mut i: usize = 0;
        while i < vector_Edge::size(&raw const new_subpath) {
            vector_Edge::__Cr_push_back_Edge_ref_e7e10(
                &raw mut new_path,
                vector_Edge::op_index(&raw mut new_subpath, i),
            );
            i = i.wrapping_add(1);
        }
        // Found a node in the original path, so we append the remaining substring
        // of the original path.
        if (*vector_optional_i32::op_index(&raw mut sink_states_first_appearance, to_state_id as usize))
            .base
            .base
            .base
            .base
            .base
            .__Cr_has_value_const_aec2f()
        {
            let mut i = *optional_i32::__Cr_op_deref_ddeea(vector_optional_i32::op_index(
                &raw mut sink_states_first_appearance,
                to_state_id as usize,
            )) as usize;
            while i < vector_Edge::size(path) {
                vector_Edge::__Cr_push_back_Edge_ref_e7e10(&raw mut new_path, vector_Edge::op_index(path, i));
                i = i.wrapping_add(1);
            }
        }
        Self::ValidatePathRoundtrip(this, &raw const new_path);
        vector_Edge::__Cr_op_assign_vector_Edge_ref_766ec(path, &raw mut new_path);
    }

    pub unsafe fn GetPrinter(this: *const Self) -> StringPrinter { StringPrinter { _empty: 0 } }

    pub unsafe fn GetValue(ret: *mut string, this: *const Self, v: *const vector_Edge) {
        let mut val = rt::room!(StatusOr_string);
        RegexpDFA::PathToString(&raw mut val, &raw const (*this).dfa_, v);
        let _val = rt::guard(&raw mut val);
        {
            rt::temp!(t_1, LogMessageFatal);
            if !StatusOr_string::ok(&raw const val) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_regexp_impl.cc".as_ptr(),
                    105,
                    c"val.ok()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_19(
                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                    c"Corpus is invalid!".as_ptr() as *const [i8; 19],
                ));
            }
        }
        string::__Cr_ctor_string_ref_366d5(
            ret,
            OperatorBase_string::internal_statusor_op_deref_5b75a(&raw mut val as *mut OperatorBase_string),
        );
    }

    pub unsafe fn FromValue(ret: *mut optional_vector_Edge, this: *const Self, v: *const string) {
        let mut path = rt::room!(StatusOr_vector_Edge);
        RegexpDFA::StringToPath(&raw mut path, &raw const (*this).dfa_, string::to_string_view(v));
        let _path = rt::guard(&raw mut path);
        if !StatusOr_vector_Edge::ok(&raw const path) {
            *ret = optional_vector_Edge::new(nullopt);
            return;
        }
        optional_vector_Edge::ctor_vector_Edge_ref_0(
            ret,
            OperatorBase_vector_Edge::op_deref(&raw mut path as *mut OperatorBase_vector_Edge),
        );
    }

    pub unsafe fn ParseCorpus(ret: *mut optional_vector_Edge, this: *const Self, obj: *const IRObject) {
        let mut subs = IRObject::Subs(obj);
        if !optional_Span_const_IRObject::to_bool(&raw const subs) {
            *ret = optional_vector_Edge::new(nullopt);
            return;
        }
        if (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() % 2 != 0 {
            *ret = optional_vector_Edge::new(nullopt);
            return;
        }
        let mut corpus_value = vector_Edge::new();
        let _corpus_value = rt::guard(&raw mut corpus_value);
        let mut i: usize = 0;
        while i < (*optional_Span_const_IRObject::op_arrow(&raw mut subs)).size() {
            let mut from_state_id =
                IRObject::ToCorpus_i32((*optional_Span_const_IRObject::op_deref(&raw mut subs)).op_index(i));
            let mut edge_index = IRObject::ToCorpus_i32(
                (*optional_Span_const_IRObject::op_deref(&raw mut subs)).op_index(i.wrapping_add(1)),
            );
            if !from_state_id.base.base.base.base.base.__Cr_has_value_const_aec2f()
                || !edge_index.base.base.base.base.base.__Cr_has_value_const_aec2f()
            {
                *ret = optional_vector_Edge::new(nullopt);
                return;
            }
            vector_Edge::__Cr_push_back_Edge_ref_637d6(
                &raw mut corpus_value,
                &mut RegexpDFA_Edge {
                    from_state_id: *optional_i32::__Cr_op_deref_ddeea(&raw mut from_state_id),
                    edge_index: *optional_i32::__Cr_op_deref_ddeea(&raw mut edge_index),
                },
            );
            i = i.wrapping_add(2);
        }
        *ret = optional_vector_Edge::new_vector_Edge_0(&raw mut corpus_value);
    }

    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, path: *const vector_Edge) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        for edge in rt::each(vector_Edge::begin_const(path).__i_, vector_Edge::end_const(path).__i_) {
            {
                rt::temp!(t_1, IRObject);
                IRObject::FromCorpus_i32(t_1.p(), (*edge).from_state_id);
                vector_IRObject::push_back(subs, t_1.live());
            }
            {
                rt::temp!(t_2, IRObject);
                IRObject::FromCorpus_i32(t_2.p(), (*edge).edge_index);
                vector_IRObject::push_back(subs, t_2.live());
            }
        }
        _obj.forget();
    }

    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const vector_Edge) {
        // Check whether this is a valid path in the DFA.
        let mut str_ = rt::room!(StatusOr_string);
        RegexpDFA::PathToString(&raw mut str_, &raw const (*this).dfa_, corpus_value);
        let _str = rt::guard(&raw mut str_);
        if StatusOr_string::ok(&raw const str_) {
            OkStatus(ret);
            return;
        }
        {
            let mut t_2 = rt::room!(AlphaNum);
            let mut t_3 = rt::room!(AlphaNum);
            let mut t_4 = rt::room!(AlphaNum);
            rt::temp!(t_1, string);
            Prefix(
                ret,
                StatusOr_string::status_const(&raw const str_),
                string::to_string_view({
                    StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
                        t_1.p(),
                        {
                            t_2 = AlphaNum::new(c"Invalid value for InRegexp(\"".as_ptr());
                            &raw const t_2
                        },
                        {
                            t_3 = AlphaNum::new_allocator_i8(&raw const (*this).regex_str_);
                            &raw const t_3
                        },
                        {
                            t_4 = AlphaNum::new(c"\")".as_ptr());
                            &raw const t_4
                        },
                    );
                    t_1.live()
                }),
            );
        }
    }

    pub unsafe fn ValidatePathRoundtrip(this: *const Self, path: *const vector_Edge) {
        let mut str_ = rt::room!(StatusOr_string);
        RegexpDFA::PathToString(&raw mut str_, &raw const (*this).dfa_, path);
        let _str = rt::guard(&raw mut str_);
        {
            rt::temp!(t_1, LogMessageFatal);
            if !StatusOr_string::ok(&raw const str_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_regexp_impl.cc".as_ptr(),
                    153,
                    c"str.ok()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_25(
                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                    c"Invalid path in the DFA!".as_ptr() as *const [i8; 25],
                ));
            }
        }
        let mut new_path = rt::room!(StatusOr_vector_Edge);
        RegexpDFA::StringToPath(
            &raw mut new_path,
            &raw const (*this).dfa_,
            string::to_string_view(OperatorBase_string::internal_statusor_op_deref_5b75a(
                &raw mut str_ as *mut OperatorBase_string,
            )),
        );
        let _new_path = rt::guard(&raw mut new_path);
        {
            rt::temp!(t_2, LogMessageFatal);
            if !StatusOr_vector_Edge::ok(&raw const new_path) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_regexp_impl.cc".as_ptr(),
                    155,
                    c"new_path.ok()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_25(
                    LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                    c"Invalid path in the DFA!".as_ptr() as *const [i8; 25],
                ));
            }
        }
    }

    pub unsafe fn ShrinkByRemoveLoop(this: *mut Self, mut prng: BitGenRef, path: *mut vector_Edge) -> bool {
        let mut state_appearances = rt::room!(vector_vector_i32);
        vector_vector_i32::ctor(&raw mut state_appearances, RegexpDFA::state_count(&raw const (*this).dfa_));
        let _state_appearances = rt::guard(&raw mut state_appearances);
        let mut i: i32 = 0;
        while (i as usize) < vector_Edge::size(path) {
            vector_i32::__Cr_push_back_i32_ref_d2721(
                vector_vector_i32::op_index(
                    &raw mut state_appearances,
                    (*vector_Edge::op_index(path, i as usize)).from_state_id as usize,
                ),
                &raw const i,
            );
            i = i.wrapping_add(1);
        }
        let mut states_with_loop = vector_i32::new();
        let _states_with_loop = rt::guard(&raw mut states_with_loop);
        let mut i: i32 = 0;
        while (i as usize) < RegexpDFA::state_count(&raw const (*this).dfa_) {
            if vector_i32::size(vector_vector_i32::op_index(&raw mut state_appearances, i as usize)) > 1 {
                vector_i32::__Cr_push_back_i32_ref_d2721(&raw mut states_with_loop, &raw const i);
            }
            i = i.wrapping_add(1);
        }
        if !vector_i32::empty(&raw const states_with_loop) {
            let rand_state_id = *vector_i32::op_index(
                &raw mut states_with_loop,
                Uniform_void_BitGenRef_ref_u32_usize(&raw mut prng, 0, vector_i32::size(&raw const states_with_loop)),
            ) as usize;
            let loop_indexes: *mut vector_i32 = vector_vector_i32::op_index(&raw mut state_appearances, rand_state_id);
            let loop_start =
                Uniform_void_BitGenRef_ref_u32_usize(&raw mut prng, 0, vector_i32::size(loop_indexes).wrapping_sub(1));
            let loop_end =
                Uniform_usize_BitGenRef_ref(&raw mut prng, loop_start.wrapping_add(1), vector_i32::size(loop_indexes));
            // Delete the detected loop.
            vector_Edge::erase(
                path,
                __wrap_iter_const_Edge_ptr::new_Edge_ptr_0(
                    vector_Edge::begin(path).op_add(*vector_i32::op_index(loop_indexes, loop_start) as isize),
                ),
                __wrap_iter_const_Edge_ptr::new_Edge_ptr_0(
                    vector_Edge::begin(path).op_add(*vector_i32::op_index(loop_indexes, loop_end) as isize),
                ),
            );
            Self::ValidatePathRoundtrip(this, path);
            return true;
        }
        false
    }

    pub unsafe fn ShrinkByFindShorterSubPath(this: *mut Self, mut prng: BitGenRef, path: *mut vector_Edge) -> bool {
        if vector_Edge::size(path) <= 1 {
            return false;
        }
        let n_trial: i32 = 40;
        let max_exploration_length: i32 = 100;
        for i in 0..n_trial {
            // Pick any state in `path` as the start of the subpath, *except* the one
            // in the last element.
            let from_index =
                Uniform_void_BitGenRef_ref_u32_usize(&raw mut prng, 0, vector_Edge::size(path).wrapping_sub(1));
            let from_state_id = (*vector_Edge::op_index(path, from_index)).from_state_id;
            // Pick a state after the "from state" as the end of the subpath.
            let mut to_index: usize = 0;
            let mut length: usize = 0;
            let mut to_state_id: i32 = 0;
            if i <= n_trial / 2 {
                // Pick any state in `path` after the "from state" as the end of the
                // subpath; this excludes the "end state".
                to_index = Uniform_usize_BitGenRef_ref(
                    &raw mut prng,
                    from_index.wrapping_add(1),
                    from_index.wrapping_add(max_exploration_length as usize).min(vector_Edge::size(path)),
                );
                to_state_id = (*vector_Edge::op_index(path, to_index)).from_state_id;
                length = to_index.wrapping_sub(from_index);
            } else {
                // If failing too many times, try to find a shorter path to the
                // end_state as a fall back. In this case, to_index isn't the index of
                // a valid element in `path`.
                to_index = vector_Edge::size(path);
                to_state_id = RegexpDFA::end_state_id(&raw const (*this).dfa_);
                length = to_index.wrapping_sub(from_index);
            }
            if length == 1 {
                continue;
            }
            let mut new_subpath = rt::room!(vector_Edge);
            RegexpDFA::FindPathWithinLengthDFS(
                &raw mut new_subpath,
                &raw mut (*this).dfa_,
                from_state_id,
                to_state_id,
                length as i32,
                prng,
            );
            let _new_subpath = rt::guard(&raw mut new_subpath);
            // If the size is unchanged, keep trying.
            if vector_Edge::size(&raw const new_subpath) == length {
                continue;
            }
            let mut new_path = rt::room!(vector_Edge);
            vector_Edge::ctor___wrap_iter_Edge_ptr_0(
                &raw mut new_path,
                vector_Edge::begin(path),
                vector_Edge::begin(path).op_add(from_index as isize),
            );
            let _new_path = rt::guard(&raw mut new_path);
            vector_Edge::insert___wrap_iter_Edge_ptr_0(
                &raw mut new_path,
                __wrap_iter_const_Edge_ptr::new_Edge_ptr_0(vector_Edge::end(&raw mut new_path)),
                vector_Edge::begin(&raw mut new_subpath),
                vector_Edge::end(&raw mut new_subpath),
            );
            let mut idx = to_index;
            while idx < vector_Edge::size(path) {
                vector_Edge::__Cr_push_back_Edge_ref_e7e10(&raw mut new_path, vector_Edge::op_index(path, idx));
                idx = idx.wrapping_add(1);
            }
            Self::ValidatePathRoundtrip(this, &raw const new_path);
            vector_Edge::__Cr_op_assign_vector_Edge_ref_766ec(path, &raw mut new_path);
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRegexpImpl {
    pub base: DomainBase_InRegexpImpl_string_vector_Edge,
    pub regex_str_: string,
    pub dfa_: RegexpDFA,
}

impl InRegexpImpl {
    #[inline]
    pub unsafe fn ctor_InRegexpImpl_ref(this: *mut Self, p1: *const Self) {
        DomainBase_InRegexpImpl_string_vector_Edge::ctor(
            this as *mut DomainBase_InRegexpImpl_string_vector_Edge,
            p1 as *const DomainBase_InRegexpImpl_string_vector_Edge,
        );
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).regex_str_, &raw const (*p1).regex_str_);
        RegexpDFA::ctor(&raw mut (*this).dfa_, &raw const (*p1).dfa_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RegexpDFA::dtor(&raw mut (*this).dfa_);
        string::dtor(&raw mut (*this).regex_str_);
        DomainBase_InRegexpImpl_string_vector_Edge::dtor(this as *mut DomainBase_InRegexpImpl_string_vector_Edge);
    }
}
