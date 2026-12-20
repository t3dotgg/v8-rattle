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

use crate::imports::{construct_with_file_and_failure_msg, str_cat_with_c};
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{bernoulli, uniform_bit_gen_ref, uniform_bit_gen_ref_u32};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::types::span::Span;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalMoveBaseRegexpDFAEdgeVector, optional, optional_2};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{
    VectorI32Allocator, VectorI32OptionalAllocator, VectorI32VectorAllocator, VectorIRObject,
    VectorRegexpDFAEdgeAllocator,
};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{GetValue, Init, Mutate};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBaseInRegexpImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::GetPrinter;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{RegexpDFA, RegexpDFAEdge};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::StringPrinter;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRegexpImpl {
    pub base: DomainBaseInRegexpImpl,
    pub regex_str: basic_string<i8>,
    pub dfa: RegexpDFA,
}

impl InRegexpImpl {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        DomainBaseInRegexpImpl::construct_copy(
            this as *mut DomainBaseInRegexpImpl,
            p1 as *const DomainBaseInRegexpImpl,
        );
        <basic_string<i8>>::construct_copy(&raw mut (*this).regex_str, &raw const (*p1).regex_str);
        RegexpDFA::construct_copy(&raw mut (*this).dfa, &raw const (*p1).dfa);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RegexpDFA::destroy(&raw mut (*this).dfa);
        <basic_string<i8>>::destroy(&raw mut (*this).regex_str);
        DomainBaseInRegexpImpl::destroy_2(this as *mut DomainBaseInRegexpImpl);
    }

    pub unsafe fn construct(this: *mut Self, regex_str: basic_string_view<i8, CharTraitsI8>) {
        *(this as *mut DomainBaseInRegexpImpl) = DomainBaseInRegexpImpl::new();
        <basic_string<i8>>::construct_with_t(&raw mut (*this).regex_str, regex_str, rt::zeroed!(allocator<i8>));
        RegexpDFA::create(&raw mut (*this).dfa, <basic_string<i8>>::to_string_view(&raw const (*this).regex_str));
    }

    pub unsafe fn init(ret: *mut VectorRegexpDFAEdgeAllocator, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_2<VectorRegexpDFAEdgeAllocator, OptionalMoveBaseRegexpDFAEdgeVector>);
            DomainBaseInRegexpImpl::maybe_get_random_seed::<(), (), ()>(
                &raw mut seed,
                this as *mut DomainBaseInRegexpImpl,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<VectorRegexpDFAEdgeAllocator, OptionalMoveBaseRegexpDFAEdgeVector>::to_bool(&raw const seed)
            {
                VectorRegexpDFAEdgeAllocator::construct_copy(
                    ret,
                    optional_2::<VectorRegexpDFAEdgeAllocator, OptionalMoveBaseRegexpDFAEdgeVector>::deref_mut(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        rt::local!(path, StatusOr<VectorRegexpDFAEdgeAllocator>);
        {
            rt::temp!(t, basic_string<i8>);
            RegexpDFA::generate_string(t.p(), &raw mut (*this).dfa, prng);
            RegexpDFA::string_to_path(path, &raw const (*this).dfa, <basic_string<i8>>::to_string_view(t.live()));
        }
        let _path = rt::guard(path);
        {
            rt::temp!(t, LogMessageFatal);
            if !<StatusOr<VectorRegexpDFAEdgeAllocator>>::ok(path) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_regexp_impl.cc".as_ptr(),
                    48,
                    c"path.ok()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<33>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Init should generate valid paths\0"),
                ));
            }
        }
        VectorRegexpDFAEdgeAllocator::construct_copy(
            ret,
            OperatorBase::<VectorRegexpDFAEdgeAllocator>::deref_mut(
                path as *mut OperatorBase<VectorRegexpDFAEdgeAllocator>,
            ),
        );
    }
}

impl Init<VectorRegexpDFAEdgeAllocator, (), ()> for InRegexpImpl {
    #[inline(always)]
    unsafe fn init(ret: *mut VectorRegexpDFAEdgeAllocator, this: *mut Self, prng: BitGenRef) {
        InRegexpImpl::init(ret, this, prng)
    }
}

impl InRegexpImpl {
    /// Strategy: Parse the input string into a path in the DFA. Pick a node in the
    /// path and random walk from the node until we reach an end state or go back
    /// to the original path.
    pub unsafe fn mutate(
        this: *mut Self,
        path: *mut VectorRegexpDFAEdgeAllocator,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if only_shrink {
            // Fast path to remove loop.
            if bernoulli(&raw mut prng, 0.5) {
                if Self::shrink_by_remove_loop(this, prng, path) {
                    return;
                }
            }
            if Self::shrink_by_find_shorter_sub_path(this, prng, path) {
                return;
            }
            return;
        }
        let rand_offset = uniform_bit_gen_ref_u32(&raw mut prng, 0, VectorRegexpDFAEdgeAllocator::size(path));
        // Maps states to the path index of their first appearance. We want the
        // mutation to be minimal, so if a state appears multiple times in the path,
        // we only keep the index of its first appearance.
        rt::object!(
            sink_states_first_appearance =
                VectorI32OptionalAllocator::construct(RegexpDFA::state_count(&raw const (*this).dfa))
        );
        let mut i = rand_offset;
        while i < VectorRegexpDFAEdgeAllocator::size(path) {
            'next: {
                let state_id = (*VectorRegexpDFAEdgeAllocator::index(path, i)).from_state_id;
                if (*VectorI32OptionalAllocator::index(sink_states_first_appearance, state_id as usize))
                    .base
                    .base
                    .base
                    .base
                    .base
                    .has_value()
                {
                    break 'next;
                }
                optional::<i32>::assign_v_i32(
                    VectorI32OptionalAllocator::index(sink_states_first_appearance, state_id as usize),
                    i,
                );
            }
            i = i.wrapping_add(1);
        }
        rt::object!(
            VectorRegexpDFAEdgeAllocator,
            new_subpath = RegexpDFA::find_path(
                &raw mut (*this).dfa,
                (*VectorRegexpDFAEdgeAllocator::index(path, rand_offset)).from_state_id,
                sink_states_first_appearance,
                prng
            )
        );
        let to_state_id = (*VectorRegexpDFAEdgeAllocator::back(new_subpath)).from_state_id;
        VectorRegexpDFAEdgeAllocator::pop_back(new_subpath);
        rt::scoped!(VectorRegexpDFAEdgeAllocator, new_path = VectorRegexpDFAEdgeAllocator::new());
        for i in 0..rand_offset {
            VectorRegexpDFAEdgeAllocator::push_back(&raw mut new_path, *VectorRegexpDFAEdgeAllocator::index(path, i));
        }
        let mut i: usize = 0;
        while i < VectorRegexpDFAEdgeAllocator::size(new_subpath) {
            VectorRegexpDFAEdgeAllocator::push_back(
                &raw mut new_path,
                *VectorRegexpDFAEdgeAllocator::index(new_subpath, i),
            );
            i += 1;
        }
        // Found a node in the original path, so we append the remaining substring
        // of the original path.
        if (*VectorI32OptionalAllocator::index(sink_states_first_appearance, to_state_id as usize))
            .base
            .base
            .base
            .base
            .base
            .has_value()
        {
            let mut i = *optional::<i32>::deref_mut(VectorI32OptionalAllocator::index(
                sink_states_first_appearance,
                to_state_id as usize,
            )) as usize;
            while i < VectorRegexpDFAEdgeAllocator::size(path) {
                VectorRegexpDFAEdgeAllocator::push_back(
                    &raw mut new_path,
                    *VectorRegexpDFAEdgeAllocator::index(path, i),
                );
                i += 1;
            }
        }
        Self::validate_path_roundtrip(this, &raw const new_path);
        VectorRegexpDFAEdgeAllocator::assign_move(path, &raw mut new_path);
    }
}

impl Mutate<VectorRegexpDFAEdgeAllocator, (), (), (), ()> for InRegexpImpl {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        path: *mut VectorRegexpDFAEdgeAllocator,
        prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        InRegexpImpl::mutate(this, path, prng, p3, only_shrink)
    }
}

impl InRegexpImpl {
    pub unsafe fn get_printer(this: *const Self) -> StringPrinter { StringPrinter { _empty: 0 } }
}

impl GetPrinter for InRegexpImpl {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> StringPrinter { InRegexpImpl::get_printer(this) }
}

impl InRegexpImpl {
    pub unsafe fn get_value(ret: *mut basic_string<i8>, this: *const Self, v: *const VectorRegexpDFAEdgeAllocator) {
        rt::object!(StatusOr<basic_string<i8>>, val = RegexpDFA::path_to_string(&raw const (*this).dfa, v));
        {
            rt::temp!(t, LogMessageFatal);
            if !<StatusOr<basic_string<i8>>>::ok(val) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_regexp_impl.cc".as_ptr(),
                    105,
                    c"val.ok()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<19>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"Corpus is invalid!\0"),
                ));
            }
        }
        <basic_string<i8>>::construct_copy(
            ret,
            OperatorBase::<basic_string<i8>>::deref_mut(val as *mut OperatorBase<basic_string<i8>>),
        );
    }
}

impl GetValue<basic_string<i8>, VectorRegexpDFAEdgeAllocator, ()> for InRegexpImpl {
    #[inline(always)]
    unsafe fn get_value(ret: *mut basic_string<i8>, this: *const Self, v: *const VectorRegexpDFAEdgeAllocator) {
        InRegexpImpl::get_value(ret, this, v)
    }
}

impl InRegexpImpl {
    pub unsafe fn from_value(
        ret: *mut optional_2<VectorRegexpDFAEdgeAllocator, OptionalMoveBaseRegexpDFAEdgeVector>,
        this: *const Self,
        v: *const basic_string<i8>,
    ) {
        rt::object!(
            StatusOr<VectorRegexpDFAEdgeAllocator>,
            path = RegexpDFA::string_to_path(&raw const (*this).dfa, <basic_string<i8>>::to_string_view(v))
        );
        if !<StatusOr<VectorRegexpDFAEdgeAllocator>>::ok(path) {
            *ret = optional_2::<VectorRegexpDFAEdgeAllocator, OptionalMoveBaseRegexpDFAEdgeVector>::from_nullopt_t(
                NULLOPT,
            );
            return;
        }
        optional_2::<VectorRegexpDFAEdgeAllocator, OptionalMoveBaseRegexpDFAEdgeVector>::construct_from_v_ref(
            ret,
            OperatorBase::<VectorRegexpDFAEdgeAllocator>::deref_mut(
                path as *mut OperatorBase<VectorRegexpDFAEdgeAllocator>,
            ),
        );
    }

    pub unsafe fn parse_corpus(
        ret: *mut optional_2<VectorRegexpDFAEdgeAllocator, OptionalMoveBaseRegexpDFAEdgeVector>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        let mut subs = IRObject::subs(obj);
        if !optional::<Span<IRObject>>::to_bool_2(&raw const subs) {
            *ret = optional_2::<VectorRegexpDFAEdgeAllocator, OptionalMoveBaseRegexpDFAEdgeVector>::from_nullopt_t(
                NULLOPT,
            );
            return;
        }
        if (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() % 2 != 0 {
            *ret = optional_2::<VectorRegexpDFAEdgeAllocator, OptionalMoveBaseRegexpDFAEdgeVector>::from_nullopt_t(
                NULLOPT,
            );
            return;
        }
        rt::scoped!(VectorRegexpDFAEdgeAllocator, corpus_value = VectorRegexpDFAEdgeAllocator::new());
        let mut i: usize = 0;
        while i < (*optional::<Span<IRObject>>::arrow_mut(&raw mut subs)).size() {
            let mut from_state_id =
                IRObject::to_corpus_i32((*optional::<Span<IRObject>>::deref_mut_2(&raw mut subs)).index(i));
            let mut edge_index =
                IRObject::to_corpus_i32((*optional::<Span<IRObject>>::deref_mut_2(&raw mut subs)).index(i + 1));
            if !from_state_id.base.base.base.base.base.has_value() || !edge_index.base.base.base.base.base.has_value() {
                *ret = optional_2::<VectorRegexpDFAEdgeAllocator, OptionalMoveBaseRegexpDFAEdgeVector>::from_nullopt_t(
                    NULLOPT,
                );
                return;
            }
            VectorRegexpDFAEdgeAllocator::push_back_move_move(
                &raw mut corpus_value,
                RegexpDFAEdge {
                    from_state_id: *optional::<i32>::deref_mut(&raw mut from_state_id),
                    edge_index: *optional::<i32>::deref_mut(&raw mut edge_index),
                },
            );
            i = i.wrapping_add(2);
        }
        *ret = optional_2::<VectorRegexpDFAEdgeAllocator, OptionalMoveBaseRegexpDFAEdgeVector>::from_v(
            &raw mut corpus_value,
        );
    }

    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, path: *const VectorRegexpDFAEdgeAllocator) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::mutable_subs(ret);
        for edge in rt::each(
            VectorRegexpDFAEdgeAllocator::begin_const(path).__i,
            VectorRegexpDFAEdgeAllocator::end_const(path).__i,
        ) {
            {
                rt::temp!(t, IRObject);
                IRObject::from_corpus::<i32>(t.p(), (*edge).from_state_id);
                VectorIRObject::push_back_move_move_3(subs, t.live());
            }
            {
                rt::temp!(t, IRObject);
                IRObject::from_corpus::<i32>(t.p(), (*edge).edge_index);
                VectorIRObject::push_back_move_move_3(subs, t.live());
            }
        }
        core::mem::forget(_obj);
    }

    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const VectorRegexpDFAEdgeAllocator,
    ) {
        // Check whether this is a valid path in the DFA.
        rt::object!(StatusOr<basic_string<i8>>, str_ = RegexpDFA::path_to_string(&raw const (*this).dfa, corpus_value));
        if <StatusOr<basic_string<i8>>>::ok(str_) {
            ok_status(ret);
            return;
        }
        {
            let mut t = rt::room!(AlphaNum);
            let mut t_2 = rt::room!(AlphaNum);
            let mut t_3 = rt::room!(AlphaNum);
            rt::temp!(t_4, basic_string<i8>);
            prefix(
                ret,
                <StatusOr<basic_string<i8>>>::status(str_),
                <basic_string<i8>>::to_string_view({
                    str_cat_with_c(
                        t_4.p(),
                        {
                            t = AlphaNum::new(c"Invalid value for InRegexp(\"".as_ptr());
                            &raw const t
                        },
                        {
                            t_2 = AlphaNum::from_string(&raw const (*this).regex_str);
                            &raw const t_2
                        },
                        {
                            t_3 = AlphaNum::new(c"\")".as_ptr());
                            &raw const t_3
                        },
                    );
                    t_4.live()
                }),
            );
        }
    }

    pub unsafe fn validate_path_roundtrip(this: *const Self, path: *const VectorRegexpDFAEdgeAllocator) {
        rt::object!(StatusOr<basic_string<i8>>, str_ = RegexpDFA::path_to_string(&raw const (*this).dfa, path));
        {
            rt::temp!(t, LogMessageFatal);
            if !<StatusOr<basic_string<i8>>>::ok(str_) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_regexp_impl.cc".as_ptr(),
                    153,
                    c"str.ok()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<25>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"Invalid path in the DFA!\0"),
                ));
            }
        }
        rt::object!(
            StatusOr<VectorRegexpDFAEdgeAllocator>,
            new_path = RegexpDFA::string_to_path(
                &raw const (*this).dfa,
                <basic_string<i8>>::to_string_view(OperatorBase::<basic_string<i8>>::deref_mut(
                    str_ as *mut OperatorBase<basic_string<i8>>
                ))
            )
        );
        {
            rt::temp!(t, LogMessageFatal);
            if !<StatusOr<VectorRegexpDFAEdgeAllocator>>::ok(new_path) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_regexp_impl.cc".as_ptr(),
                    155,
                    c"new_path.ok()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<25>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"Invalid path in the DFA!\0"),
                ));
            }
        }
    }

    /// Remove a random loop in the DFA path and return the string from the
    /// modified path. A loop is a subpath that starts and ends with the same
    /// state.
    pub unsafe fn shrink_by_remove_loop(
        this: *mut Self,
        mut prng: BitGenRef,
        path: *mut VectorRegexpDFAEdgeAllocator,
    ) -> bool {
        rt::object!(
            state_appearances = VectorI32VectorAllocator::construct(RegexpDFA::state_count(&raw const (*this).dfa))
        );
        let mut i: i32 = 0;
        while (i as usize) < VectorRegexpDFAEdgeAllocator::size(path) {
            VectorI32Allocator::push_back(
                VectorI32VectorAllocator::index(
                    state_appearances,
                    (*VectorRegexpDFAEdgeAllocator::index(path, i as usize)).from_state_id as usize,
                ),
                i,
            );
            i = i.wrapping_add(1);
        }
        rt::scoped!(VectorI32Allocator, states_with_loop = VectorI32Allocator::new());
        let mut i: i32 = 0;
        while (i as usize) < RegexpDFA::state_count(&raw const (*this).dfa) {
            if VectorI32Allocator::size(VectorI32VectorAllocator::index(state_appearances, i as usize)) > 1 {
                VectorI32Allocator::push_back(&raw mut states_with_loop, i);
            }
            i = i.wrapping_add(1);
        }
        if !VectorI32Allocator::empty(&raw const states_with_loop) {
            let rand_state_id = *VectorI32Allocator::index(
                &raw mut states_with_loop,
                uniform_bit_gen_ref_u32(&raw mut prng, 0, VectorI32Allocator::size(&raw const states_with_loop)),
            ) as usize;
            let loop_indexes = VectorI32VectorAllocator::index(state_appearances, rand_state_id);
            let loop_start =
                uniform_bit_gen_ref_u32(&raw mut prng, 0, VectorI32Allocator::size(loop_indexes).wrapping_sub(1));
            let loop_end = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(
                &raw mut prng,
                loop_start.wrapping_add(1),
                VectorI32Allocator::size(loop_indexes),
            );
            // Delete the detected loop.
            VectorRegexpDFAEdgeAllocator::erase_wrap_iter(
                path,
                __wrap_iter::<*const RegexpDFAEdge>::from_ptr(
                    VectorRegexpDFAEdgeAllocator::begin(path)
                        .add(*VectorI32Allocator::index(loop_indexes, loop_start) as isize),
                ),
                __wrap_iter::<*const RegexpDFAEdge>::from_ptr(
                    VectorRegexpDFAEdgeAllocator::begin(path)
                        .add(*VectorI32Allocator::index(loop_indexes, loop_end) as isize),
                ),
            );
            Self::validate_path_roundtrip(this, path);
            return true;
        }
        false
    }

    /// Randomly pick a subpath and try to replace it with a shorter one. As this
    /// might fail we keep trying until success or the maximum number of trials is
    /// reached.
    pub unsafe fn shrink_by_find_shorter_sub_path(
        this: *mut Self,
        mut prng: BitGenRef,
        path: *mut VectorRegexpDFAEdgeAllocator,
    ) -> bool {
        if VectorRegexpDFAEdgeAllocator::size(path) <= 1 {
            return false;
        }
        let n_trial: i32 = 40;
        let max_exploration_length: i32 = 100;
        for i in 0..n_trial {
            // Pick any state in `path` as the start of the subpath, *except* the one
            // in the last element.
            let from_index =
                uniform_bit_gen_ref_u32(&raw mut prng, 0, VectorRegexpDFAEdgeAllocator::size(path).wrapping_sub(1));
            let from_state_id = (*VectorRegexpDFAEdgeAllocator::index(path, from_index)).from_state_id;
            // Pick a state after the "from state" as the end of the subpath.
            let to_index: usize;
            let length: usize;
            let to_state_id: i32;
            if i <= 40 / 2 {
                // Pick any state in `path` after the "from state" as the end of the
                // subpath; this excludes the "end state".
                to_index = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(
                    &raw mut prng,
                    from_index.wrapping_add(1),
                    from_index
                        .wrapping_add(max_exploration_length as usize)
                        .min(VectorRegexpDFAEdgeAllocator::size(path)),
                );
                to_state_id = (*VectorRegexpDFAEdgeAllocator::index(path, to_index)).from_state_id;
                length = to_index.wrapping_sub(from_index);
            } else {
                // If failing too many times, try to find a shorter path to the
                // end_state as a fall back. In this case, to_index isn't the index of
                // a valid element in `path`.
                to_index = VectorRegexpDFAEdgeAllocator::size(path);
                to_state_id = RegexpDFA::end_state_id(&raw const (*this).dfa);
                length = to_index.wrapping_sub(from_index);
            }
            if length == 1 {
                continue;
            }
            rt::object!(
                VectorRegexpDFAEdgeAllocator,
                new_subpath = RegexpDFA::find_path_within_length_dfs(
                    &raw mut (*this).dfa,
                    from_state_id,
                    to_state_id,
                    length as i32,
                    prng
                )
            );
            // If the size is unchanged, keep trying.
            if VectorRegexpDFAEdgeAllocator::size(new_subpath) == length {
                continue;
            }
            rt::object!(
                VectorRegexpDFAEdgeAllocator,
                new_path = VectorRegexpDFAEdgeAllocator::construct_with_first_first::<
                    __wrap_iter<*mut RegexpDFAEdge>,
                    *mut RegexpDFAEdge,
                >(
                    VectorRegexpDFAEdgeAllocator::begin(path),
                    VectorRegexpDFAEdgeAllocator::begin(path).add(from_index as isize)
                )
            );
            VectorRegexpDFAEdgeAllocator::insert_with_last(
                new_path,
                __wrap_iter::<*const RegexpDFAEdge>::from_ptr(VectorRegexpDFAEdgeAllocator::end(new_path)),
                VectorRegexpDFAEdgeAllocator::begin(new_subpath),
                VectorRegexpDFAEdgeAllocator::end(new_subpath),
            );
            let mut idx = to_index;
            while idx < VectorRegexpDFAEdgeAllocator::size(path) {
                VectorRegexpDFAEdgeAllocator::push_back(new_path, *VectorRegexpDFAEdgeAllocator::index(path, idx));
                idx += 1;
            }
            Self::validate_path_roundtrip(this, new_path);
            VectorRegexpDFAEdgeAllocator::assign_move(path, new_path);
            return true;
        }
        false
    }
}
