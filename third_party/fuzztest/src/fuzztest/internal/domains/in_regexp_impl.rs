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
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_vector_Edge_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    __Cr_vector_Edge_d92ad, vector_IRObject, vector_i32, vector_optional_i32, vector_vector_i32,
};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{
    Bernoulli_BitGenRef_ref, Uniform_usize_BitGenRef_ref, Uniform_void_BitGenRef_ref_u32_usize,
};
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::{OkStatus, Status};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBase_InRegexpImpl_string_vector_Edge;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{RegexpDFA, RegexpDFA_Edge};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::Prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::StringPrinter;

impl InRegexpImpl {
    pub unsafe fn ctor(this: *mut Self, regex_str: basic_string_view<i8, char_traits_i8>) {
        *(this as *mut DomainBase_InRegexpImpl_string_vector_Edge) =
            DomainBase_InRegexpImpl_string_vector_Edge::domain_implementor_new_89687();
        <basic_string<i8>>::ctor_string_view_0(&raw mut (*this).regex_str_, regex_str, rt::zeroed!(allocator<i8>));
        RegexpDFA::Create(&raw mut (*this).dfa_, <basic_string<i8>>::to_string_view(&raw const (*this).regex_str_));
    }

    pub unsafe fn Init(ret: *mut __Cr_vector_Edge_d92ad, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<__Cr_vector_Edge_d92ad, __optional_move_base_vector_Edge_0>);
            DomainBase_InRegexpImpl_string_vector_Edge::domain_implementor_MaybeGetRandomSeed_BitGenRef_241c1(
                &raw mut seed,
                this as *mut DomainBase_InRegexpImpl_string_vector_Edge,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<__Cr_vector_Edge_d92ad, __optional_move_base_vector_Edge_0>::__Cr_to_bool_const_a5a8d(&raw const seed) {
                __Cr_vector_Edge_d92ad::__Cr_ctor_T_b7b0f(ret, __Cr_optional_695cf::<__Cr_vector_Edge_d92ad, __optional_move_base_vector_Edge_0>::__Cr_op_deref_6c06b(&raw mut seed));
                return;
            }
        }
        rt::local!(path, StatusOr<__Cr_vector_Edge_d92ad>);
        {
            rt::temp!(t_1, basic_string<i8>);
            RegexpDFA::GenerateString(t_1.p(), &raw mut (*this).dfa_, prng);
            RegexpDFA::StringToPath(path, &raw const (*this).dfa_, <basic_string<i8>>::to_string_view(t_1.live()));
        }
        let _path = rt::guard(path);
        {
            rt::temp!(t_2, LogMessageFatal);
            if !<StatusOr<__Cr_vector_Edge_d92ad>>::absl_ok_const_2a577(path) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_regexp_impl.cc".as_ptr(),
                    48,
                    c"path.ok()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<33>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Init should generate valid paths".as_ptr() as *const [i8; 33],
                ));
            }
        }
        __Cr_vector_Edge_d92ad::__Cr_ctor_T_b7b0f(
            ret,
            OperatorBase::<__Cr_vector_Edge_d92ad>::internal_statusor_op_deref_a93c3(
                path as *mut OperatorBase<__Cr_vector_Edge_d92ad>,
            ),
        );
    }

    /// Strategy: Parse the input string into a path in the DFA. Pick a node in the
    /// path and random walk from the node until we reach an end state or go back
    /// to the original path.
    pub unsafe fn Mutate(
        this: *mut Self,
        path: *mut __Cr_vector_Edge_d92ad,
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
        let rand_offset = Uniform_void_BitGenRef_ref_u32_usize(&raw mut prng, 0, __Cr_vector_Edge_d92ad::size(path));
        // Maps states to the path index of their first appearance. We want the
        // mutation to be minimal, so if a state appears multiple times in the path,
        // we only keep the index of its first appearance.
        rt::local!(sink_states_first_appearance, vector_optional_i32);
        vector_optional_i32::__Cr_ctor_usize_aa30b(
            sink_states_first_appearance,
            RegexpDFA::state_count(&raw const (*this).dfa_),
        );
        let _sink_states_first_appearance = rt::guard(sink_states_first_appearance);
        let mut i = rand_offset;
        while i < __Cr_vector_Edge_d92ad::size(path) {
            'next: {
                let state_id = (*__Cr_vector_Edge_d92ad::op_index(path, i)).from_state_id;
                if (*vector_optional_i32::op_index(sink_states_first_appearance, state_id as usize))
                    .base
                    .base
                    .base
                    .base
                    .base
                    .__Cr_has_value_const_bef97()
                {
                    break 'next;
                }
                __Cr_optional_15d95::<i32>::op_assign_usize_ref_0(
                    vector_optional_i32::op_index(sink_states_first_appearance, state_id as usize),
                    i,
                );
            }
            i = i.wrapping_add(1);
        }
        rt::local!(new_subpath, __Cr_vector_Edge_d92ad);
        RegexpDFA::FindPath(
            new_subpath,
            &raw mut (*this).dfa_,
            (*__Cr_vector_Edge_d92ad::op_index(path, rand_offset)).from_state_id,
            sink_states_first_appearance,
            prng,
        );
        let _new_subpath = rt::guard(new_subpath);
        let to_state_id = (*__Cr_vector_Edge_d92ad::back(new_subpath)).from_state_id;
        __Cr_vector_Edge_d92ad::__Cr_pop_back_a6347(new_subpath);
        let mut new_path = __Cr_vector_Edge_d92ad::new();
        let _new_path = rt::guard(&raw mut new_path);
        for i in 0..rand_offset {
            __Cr_vector_Edge_d92ad::__Cr_push_back_T_7444b(
                &raw mut new_path,
                *__Cr_vector_Edge_d92ad::op_index(path, i),
            );
        }
        let mut i: usize = 0;
        while i < __Cr_vector_Edge_d92ad::size(new_subpath) {
            __Cr_vector_Edge_d92ad::__Cr_push_back_T_7444b(
                &raw mut new_path,
                *__Cr_vector_Edge_d92ad::op_index(new_subpath, i),
            );
            i = i.wrapping_add(1);
        }
        // Found a node in the original path, so we append the remaining substring
        // of the original path.
        if (*vector_optional_i32::op_index(sink_states_first_appearance, to_state_id as usize))
            .base
            .base
            .base
            .base
            .base
            .__Cr_has_value_const_bef97()
        {
            let mut i = *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(vector_optional_i32::op_index(
                sink_states_first_appearance,
                to_state_id as usize,
            )) as usize;
            while i < __Cr_vector_Edge_d92ad::size(path) {
                __Cr_vector_Edge_d92ad::__Cr_push_back_T_7444b(
                    &raw mut new_path,
                    *__Cr_vector_Edge_d92ad::op_index(path, i),
                );
                i = i.wrapping_add(1);
            }
        }
        Self::ValidatePathRoundtrip(this, &raw const new_path);
        __Cr_vector_Edge_d92ad::__Cr_op_assign_T_3184f(path, &raw mut new_path);
    }

    pub unsafe fn GetPrinter(this: *const Self) -> StringPrinter { StringPrinter { _empty: 0 } }

    pub unsafe fn GetValue(ret: *mut basic_string<i8>, this: *const Self, v: *const __Cr_vector_Edge_d92ad) {
        rt::local!(val, StatusOr<basic_string<i8>>);
        RegexpDFA::PathToString(val, &raw const (*this).dfa_, v);
        let _val = rt::guard(val);
        {
            rt::temp!(t_1, LogMessageFatal);
            if !<StatusOr<basic_string<i8>>>::absl_ok_const_2a577(val) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_regexp_impl.cc".as_ptr(),
                    105,
                    c"val.ok()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<19>(
                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                    c"Corpus is invalid!".as_ptr() as *const [i8; 19],
                ));
            }
        }
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            ret,
            OperatorBase::<basic_string<i8>>::internal_statusor_op_deref_a93c3(
                val as *mut OperatorBase<basic_string<i8>>,
            ),
        );
    }

    pub unsafe fn FromValue(
        ret: *mut __Cr_optional_695cf<__Cr_vector_Edge_d92ad, __optional_move_base_vector_Edge_0>,
        this: *const Self,
        v: *const basic_string<i8>,
    ) {
        rt::local!(path, StatusOr<__Cr_vector_Edge_d92ad>);
        RegexpDFA::StringToPath(path, &raw const (*this).dfa_, <basic_string<i8>>::to_string_view(v));
        let _path = rt::guard(path);
        if !<StatusOr<__Cr_vector_Edge_d92ad>>::absl_ok_const_2a577(path) {
            *ret = __Cr_optional_695cf::<__Cr_vector_Edge_d92ad, __optional_move_base_vector_Edge_0>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        __Cr_optional_695cf::<__Cr_vector_Edge_d92ad, __optional_move_base_vector_Edge_0>::__Cr_ctor_T_389_dab4d(
            ret,
            OperatorBase::<__Cr_vector_Edge_d92ad>::internal_statusor_op_deref_a93c3(
                path as *mut OperatorBase<__Cr_vector_Edge_d92ad>,
            ),
        );
    }

    pub unsafe fn ParseCorpus(
        ret: *mut __Cr_optional_695cf<__Cr_vector_Edge_d92ad, __optional_move_base_vector_Edge_0>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        let mut subs = IRObject::Subs(obj);
        if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs) {
            *ret = __Cr_optional_695cf::<__Cr_vector_Edge_d92ad, __optional_move_base_vector_Edge_0>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        if (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size() % 2 != 0 {
            *ret = __Cr_optional_695cf::<__Cr_vector_Edge_d92ad, __optional_move_base_vector_Edge_0>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        let mut corpus_value = __Cr_vector_Edge_d92ad::new();
        let _corpus_value = rt::guard(&raw mut corpus_value);
        let mut i: usize = 0;
        while i < (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size() {
            let mut from_state_id = IRObject::ToCorpus_i32(
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901(&raw mut subs))
                    .absl_op_index_usize_const_f35fb(i),
            );
            let mut edge_index = IRObject::ToCorpus_i32(
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901(&raw mut subs))
                    .absl_op_index_usize_const_f35fb(i.wrapping_add(1)),
            );
            if !from_state_id.base.base.base.base.base.__Cr_has_value_const_bef97()
                || !edge_index.base.base.base.base.base.__Cr_has_value_const_bef97()
            {
                *ret = __Cr_optional_695cf::<__Cr_vector_Edge_d92ad, __optional_move_base_vector_Edge_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            __Cr_vector_Edge_d92ad::__Cr_push_back_T_780bf(
                &raw mut corpus_value,
                RegexpDFA_Edge {
                    from_state_id: *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut from_state_id),
                    edge_index: *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut edge_index),
                },
            );
            i = i.wrapping_add(2);
        }
        *ret = __Cr_optional_695cf::<__Cr_vector_Edge_d92ad, __optional_move_base_vector_Edge_0>::__Cr_new_T_389_1142f(
            &raw mut corpus_value,
        );
    }

    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, path: *const __Cr_vector_Edge_d92ad) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::MutableSubs(ret);
        for edge in
            rt::each(__Cr_vector_Edge_d92ad::begin_const(path).__i_, __Cr_vector_Edge_d92ad::end_const(path).__i_)
        {
            {
                rt::temp!(t_1, IRObject);
                IRObject::no_adl_FromCorpus_T_186_0a49b(t_1.p(), (*edge).from_state_id);
                vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
            }
            {
                rt::temp!(t_2, IRObject);
                IRObject::no_adl_FromCorpus_T_186_0a49b(t_2.p(), (*edge).edge_index);
                vector_IRObject::push_back_IRObject_ref(subs, t_2.live());
            }
        }
        core::mem::forget(_obj);
    }

    pub unsafe fn ValidateCorpusValue(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const __Cr_vector_Edge_d92ad,
    ) {
        // Check whether this is a valid path in the DFA.
        rt::local!(str_, StatusOr<basic_string<i8>>);
        RegexpDFA::PathToString(str_, &raw const (*this).dfa_, corpus_value);
        let _str = rt::guard(str_);
        if <StatusOr<basic_string<i8>>>::absl_ok_const_2a577(str_) {
            OkStatus(ret);
            return;
        }
        {
            let mut t_2 = rt::room!(AlphaNum);
            let mut t_3 = rt::room!(AlphaNum);
            let mut t_4 = rt::room!(AlphaNum);
            rt::temp!(t_1, basic_string<i8>);
            Prefix(
                ret,
                <StatusOr<basic_string<i8>>>::status_const(str_),
                <basic_string<i8>>::to_string_view({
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

    pub unsafe fn ValidatePathRoundtrip(this: *const Self, path: *const __Cr_vector_Edge_d92ad) {
        rt::local!(str_, StatusOr<basic_string<i8>>);
        RegexpDFA::PathToString(str_, &raw const (*this).dfa_, path);
        let _str = rt::guard(str_);
        {
            rt::temp!(t_1, LogMessageFatal);
            if !<StatusOr<basic_string<i8>>>::absl_ok_const_2a577(str_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_regexp_impl.cc".as_ptr(),
                    153,
                    c"str.ok()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<25>(
                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                    c"Invalid path in the DFA!".as_ptr() as *const [i8; 25],
                ));
            }
        }
        rt::local!(new_path, StatusOr<__Cr_vector_Edge_d92ad>);
        RegexpDFA::StringToPath(
            new_path,
            &raw const (*this).dfa_,
            <basic_string<i8>>::to_string_view(OperatorBase::<basic_string<i8>>::internal_statusor_op_deref_a93c3(
                str_ as *mut OperatorBase<basic_string<i8>>,
            )),
        );
        let _new_path = rt::guard(new_path);
        {
            rt::temp!(t_2, LogMessageFatal);
            if !<StatusOr<__Cr_vector_Edge_d92ad>>::absl_ok_const_2a577(new_path) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_regexp_impl.cc".as_ptr(),
                    155,
                    c"new_path.ok()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<25>(
                    LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                    c"Invalid path in the DFA!".as_ptr() as *const [i8; 25],
                ));
            }
        }
    }

    /// Remove a random loop in the DFA path and return the string from the
    /// modified path. A loop is a subpath that starts and ends with the same
    /// state.
    pub unsafe fn ShrinkByRemoveLoop(this: *mut Self, mut prng: BitGenRef, path: *mut __Cr_vector_Edge_d92ad) -> bool {
        rt::local!(state_appearances, vector_vector_i32);
        vector_vector_i32::__Cr_ctor_usize_7f8b1(state_appearances, RegexpDFA::state_count(&raw const (*this).dfa_));
        let _state_appearances = rt::guard(state_appearances);
        let mut i: i32 = 0;
        while (i as usize) < __Cr_vector_Edge_d92ad::size(path) {
            vector_i32::__Cr_push_back_T_7444b(
                vector_vector_i32::op_index(
                    state_appearances,
                    (*__Cr_vector_Edge_d92ad::op_index(path, i as usize)).from_state_id as usize,
                ),
                i,
            );
            i = i.wrapping_add(1);
        }
        let mut states_with_loop = vector_i32::new();
        let _states_with_loop = rt::guard(&raw mut states_with_loop);
        let mut i: i32 = 0;
        while (i as usize) < RegexpDFA::state_count(&raw const (*this).dfa_) {
            if vector_i32::size(vector_vector_i32::op_index(state_appearances, i as usize)) > 1 {
                vector_i32::__Cr_push_back_T_7444b(&raw mut states_with_loop, i);
            }
            i = i.wrapping_add(1);
        }
        if !vector_i32::empty(&raw const states_with_loop) {
            let rand_state_id = *vector_i32::op_index(
                &raw mut states_with_loop,
                Uniform_void_BitGenRef_ref_u32_usize(&raw mut prng, 0, vector_i32::size(&raw const states_with_loop)),
            ) as usize;
            let loop_indexes = vector_vector_i32::op_index(state_appearances, rand_state_id);
            let loop_start =
                Uniform_void_BitGenRef_ref_u32_usize(&raw mut prng, 0, vector_i32::size(loop_indexes).wrapping_sub(1));
            let loop_end =
                Uniform_usize_BitGenRef_ref(&raw mut prng, loop_start.wrapping_add(1), vector_i32::size(loop_indexes));
            // Delete the detected loop.
            __Cr_vector_Edge_d92ad::__Cr_erase_T_T_dadc1(
                path,
                __wrap_iter::<*const RegexpDFA_Edge>::new_T_56(
                    __Cr_vector_Edge_d92ad::begin(path)
                        .__Cr_op_add_isize_const_972f5(*vector_i32::op_index(loop_indexes, loop_start) as isize),
                ),
                __wrap_iter::<*const RegexpDFA_Edge>::new_T_56(
                    __Cr_vector_Edge_d92ad::begin(path)
                        .__Cr_op_add_isize_const_972f5(*vector_i32::op_index(loop_indexes, loop_end) as isize),
                ),
            );
            Self::ValidatePathRoundtrip(this, path);
            return true;
        }
        false
    }

    /// Randomly pick a subpath and try to replace it with a shorter one. As this
    /// might fail we keep trying until success or the maximum number of trials is
    /// reached.
    pub unsafe fn ShrinkByFindShorterSubPath(
        this: *mut Self,
        mut prng: BitGenRef,
        path: *mut __Cr_vector_Edge_d92ad,
    ) -> bool {
        if __Cr_vector_Edge_d92ad::size(path) <= 1 {
            return false;
        }
        let n_trial: i32 = 40;
        let max_exploration_length: i32 = 100;
        for i in 0..n_trial {
            // Pick any state in `path` as the start of the subpath, *except* the one
            // in the last element.
            let from_index = Uniform_void_BitGenRef_ref_u32_usize(
                &raw mut prng,
                0,
                __Cr_vector_Edge_d92ad::size(path).wrapping_sub(1),
            );
            let from_state_id = (*__Cr_vector_Edge_d92ad::op_index(path, from_index)).from_state_id;
            // Pick a state after the "from state" as the end of the subpath.
            let to_index: usize;
            let length: usize;
            let to_state_id: i32;
            if i <= 40 / 2 {
                // Pick any state in `path` after the "from state" as the end of the
                // subpath; this excludes the "end state".
                to_index = Uniform_usize_BitGenRef_ref(
                    &raw mut prng,
                    from_index.wrapping_add(1),
                    from_index.wrapping_add(max_exploration_length as usize).min(__Cr_vector_Edge_d92ad::size(path)),
                );
                to_state_id = (*__Cr_vector_Edge_d92ad::op_index(path, to_index)).from_state_id;
                length = to_index.wrapping_sub(from_index);
            } else {
                // If failing too many times, try to find a shorter path to the
                // end_state as a fall back. In this case, to_index isn't the index of
                // a valid element in `path`.
                to_index = __Cr_vector_Edge_d92ad::size(path);
                to_state_id = RegexpDFA::end_state_id(&raw const (*this).dfa_);
                length = to_index.wrapping_sub(from_index);
            }
            if length == 1 {
                continue;
            }
            rt::local!(new_subpath, __Cr_vector_Edge_d92ad);
            RegexpDFA::FindPathWithinLengthDFS(
                new_subpath,
                &raw mut (*this).dfa_,
                from_state_id,
                to_state_id,
                length as i32,
                prng,
            );
            let _new_subpath = rt::guard(new_subpath);
            // If the size is unchanged, keep trying.
            if __Cr_vector_Edge_d92ad::size(new_subpath) == length {
                continue;
            }
            rt::local!(new_path, __Cr_vector_Edge_d92ad);
            __Cr_vector_Edge_d92ad::__Cr_ctor_T_T_211_53e97(
                new_path,
                __Cr_vector_Edge_d92ad::begin(path),
                __Cr_vector_Edge_d92ad::begin(path).__Cr_op_add_isize_const_972f5(from_index as isize),
            );
            let _new_path = rt::guard(new_path);
            __Cr_vector_Edge_d92ad::__Cr_insert_T_T_T_542_c4e87(
                new_path,
                __wrap_iter::<*const RegexpDFA_Edge>::new_T_56(__Cr_vector_Edge_d92ad::end(new_path)),
                __Cr_vector_Edge_d92ad::begin(new_subpath),
                __Cr_vector_Edge_d92ad::end(new_subpath),
            );
            let mut idx = to_index;
            while idx < __Cr_vector_Edge_d92ad::size(path) {
                __Cr_vector_Edge_d92ad::__Cr_push_back_T_7444b(new_path, *__Cr_vector_Edge_d92ad::op_index(path, idx));
                idx = idx.wrapping_add(1);
            }
            Self::ValidatePathRoundtrip(this, new_path);
            __Cr_vector_Edge_d92ad::__Cr_op_assign_T_3184f(path, new_path);
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRegexpImpl {
    pub base: DomainBase_InRegexpImpl_string_vector_Edge,
    pub regex_str_: basic_string<i8>,
    pub dfa_: RegexpDFA,
}

impl InRegexpImpl {
    #[inline]
    pub unsafe fn ctor_InRegexpImpl_ref(this: *mut Self, p1: *const Self) {
        DomainBase_InRegexpImpl_string_vector_Edge::ctor_DomainBase_InRegexpImpl_string_vector_Edge_ref(
            this as *mut DomainBase_InRegexpImpl_string_vector_Edge,
            p1 as *const DomainBase_InRegexpImpl_string_vector_Edge,
        );
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).regex_str_, &raw const (*p1).regex_str_);
        RegexpDFA::ctor(&raw mut (*this).dfa_, &raw const (*p1).dfa_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RegexpDFA::dtor(&raw mut (*this).dfa_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).regex_str_);
        DomainBase_InRegexpImpl_string_vector_Edge::domain_implementor_dtor_07260(
            this as *mut DomainBase_InRegexpImpl_string_vector_Edge,
        );
    }
}
