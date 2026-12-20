// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_relocate_0b42, __uninitialized_allocator_relocate_0d8d,
    __uninitialized_allocator_relocate_30df, __uninitialized_allocator_relocate_3c60,
    __uninitialized_allocator_relocate_4306, __uninitialized_allocator_relocate_6eef,
    __uninitialized_allocator_relocate_78e6, __uninitialized_allocator_relocate_8f2f,
    __uninitialized_allocator_relocate_9f6f, __uninitialized_allocator_relocate_a757,
    __uninitialized_allocator_relocate_adb7, __uninitialized_allocator_relocate_allocator_EnumList_EnumList_ptr,
    __uninitialized_allocator_relocate_allocator_Hit_Hit_ptr,
    __uninitialized_allocator_relocate_allocator_Rule_Rule_ptr,
    __uninitialized_allocator_relocate_allocator_thread_thread_ptr,
};
use crate::experimental::redline::core_::builder::{Builder_MemberSlot, Builder_Slot, KnownKey, PrivateName, Variable};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    BuiltinFunction, BuiltinGlobal, BuiltinType, DiscoveredApi, DiscoveredMember, EnumList,
    Environment_DiscoveredSignatureEntry, OptionsBag,
};
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::corpus::corpus::RarityState_Entry;
use crate::experimental::redline::engine::amplifier::Rule;
use crate::experimental::redline::engine::fuzzer::Fuzzer_TargetFlagEntry;
use crate::experimental::redline::exec::coverage::{CoverageMap_Region, CoverageMap_WatchRun};
use crate::experimental::redline::fast::arena::{Arena_Destructor, Arena_Segment};
use crate::experimental::redline::fast::ast::{
    Expression, Identifier, Node, Statement, SwitchCase, TemplateElement, VariableDeclarator,
};
use crate::experimental::redline::fast::parser::Parser_FunctionState;
use crate::experimental::redline::fast::printer::NodeSpan;
use crate::experimental::redline::fast::scope::{
    Binding, Scope, ScopeBuilder_AnnexBFunction, ScopeBuilder_PendingReference,
};
use crate::experimental::redline::generators::api_generators::{HostObject, Param};
use crate::experimental::redline::generators::codegen::CodeGen_BooleanMethodCall_Candidate;
use crate::experimental::redline::generators::generator::{GenContext, Generator};
use crate::experimental::redline::generators::generators::{GenReturnOverride_Accessor, GenReturnOverride_Receiver};
use crate::experimental::redline::generators::members::ClassMemberPlan_Member;
use crate::experimental::redline::generators::values_generators::ViewInfo;
use crate::experimental::redline::generators::wasm_module::{WasmBuilder_Global, WasmSignature};
use crate::experimental::redline::minimizer::minimizer::{ExpressionSimplifier_Slot, Reducer};
use crate::experimental::redline::mutators::explore::{ExploreArg, ExploreProbe};
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::experimental::redline::mutators::probing::Hit;
use crate::lib::__algorithm::move_::__Cr_move__T_T_T_118_aa873;
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_400bf;
use crate::lib::__iterator::move_iterator::move_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_allocator_string};
use crate::lib::__memory::unique_ptr::{unique_ptr_Generator, unique_ptr_Mutator, unique_ptr_Reducer, unique_ptr_Worker};
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __Cr___split_buffer_1b0b7, __Cr___split_buffer_size_layout_1fc79,
    __Cr___split_buffer_size_layout_e771_9e771, __split_buffer_055f__ConstructTransaction, __split_buffer_51ae,
    __split_buffer_90fa__ConstructTransaction, __split_buffer_Binding_ptr_04d1__ConstructTransaction,
    __split_buffer_Binding_ptr_da25__ConstructTransaction, __split_buffer_Expression_ptr_fe4e__ConstructTransaction,
    __split_buffer_Node_ptr_19c8__ConstructTransaction, __split_buffer_ProgramPtr_bd7f,
    __split_buffer_Scope_ptr_1b29__ConstructTransaction, __split_buffer_Scope_ptr_f980__ConstructTransaction,
    __split_buffer_Statement_ptr_0980__ConstructTransaction, __split_buffer_SwitchCase_ptr_0ac0__ConstructTransaction,
    __split_buffer_Variable_e2cb__ConstructTransaction, __split_buffer_c31a, __split_buffer_pair_u32_f64_9e20,
    __split_buffer_size_layout_29ac, __split_buffer_size_layout_2a23, __split_buffer_size_layout_42d0,
    __split_buffer_size_layout_4347, __split_buffer_size_layout_54be, __split_buffer_size_layout_5f45,
    __split_buffer_size_layout_6685, __split_buffer_size_layout_66af, __split_buffer_size_layout_750e,
    __split_buffer_size_layout_7f9a, __split_buffer_size_layout_9c88, __split_buffer_size_layout_ac33,
    __split_buffer_size_layout_adc0, __split_buffer_size_layout_b612, __split_buffer_size_layout_b7b8,
    __split_buffer_size_layout_c8be, __split_buffer_size_layout_dd37, __split_buffer_size_layout_fe78,
    __split_buffer_size_layout_fee3, __split_buffer_string_a8b6__ConstructTransaction, __split_buffer_usize_3b9e,
    __split_buffer_usize_3b9e__ConstructTransaction,
};
use crate::lib::__thread::thread::thread;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::{
    pair_const_string_view_i32, pair_string_JsonValue, pair_string_view_Expression_ptr, pair_string_view_bool,
};
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Statement_ptr_35b77, vector_ArgSpec, vector_ElementOfImplCorpusType,
};
use crate::lib::string::basic_string;

impl __split_buffer_size_layout_54be {
    /// Relocates the objects in the range `[__first, __first + __n)` to the front of the buffer, then
    /// swaps `__first`, `__n`, and `__capacity` with `__begin_`, `__size_`, and `__capacity_`,
    /// respectively.
    ///
    /// Precondition: `__front_spare() == __n`.
    /// Exceptions: This function has a strong exception guarantee.
    #[inline]
    pub unsafe fn __relocate_Hit_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Hit,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Hit_Hit_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<Hit>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_adc0 {
    #[inline]
    pub unsafe fn __relocate_Rule_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Rule,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Rule_Rule_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<Rule>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_ac33 {
    #[inline]
    pub unsafe fn __relocate_BuiltinGlobal_ptr_ref(
        this: *mut Self,
        __first: *mut *mut BuiltinGlobal,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_6eef(
            &raw mut (*this).__front_cap_ as *mut allocator<BuiltinGlobal>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7f9a {
    #[inline]
    pub unsafe fn __relocate_BuiltinType_ptr_ref(
        this: *mut Self,
        __first: *mut *mut BuiltinType,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_8f2f(
            &raw mut (*this).__front_cap_ as *mut allocator<BuiltinType>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_5f45 {
    #[inline]
    pub unsafe fn __relocate_DiscoveredApi_ptr_ref(
        this: *mut Self,
        __first: *mut *mut DiscoveredApi,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_adb7(
            &raw mut (*this).__front_cap_ as *mut allocator<DiscoveredApi>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_fee3 {
    #[inline]
    pub unsafe fn __relocate_EnumList_ptr_ref(
        this: *mut Self,
        __first: *mut *mut EnumList,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_EnumList_EnumList_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<EnumList>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_6685 {
    #[inline]
    pub unsafe fn __relocate_ExploreArg_ptr_ref(
        this: *mut Self,
        __first: *mut *mut ExploreArg,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_0d8d(
            &raw mut (*this).__front_cap_ as *mut allocator<ExploreArg>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_42d0 {
    #[inline]
    pub unsafe fn __relocate_ExploreProbe_ptr_ref(
        this: *mut Self,
        __first: *mut *mut ExploreProbe,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_0b42(
            &raw mut (*this).__front_cap_ as *mut allocator<ExploreProbe>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_750e {
    #[inline]
    pub unsafe fn __relocate_TargetFlagEntry_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Fuzzer_TargetFlagEntry,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_4306(
            &raw mut (*this).__front_cap_ as *mut allocator<Fuzzer_TargetFlagEntry>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_4347 {
    #[inline]
    pub unsafe fn __relocate_GenContext_ptr_ref(
        this: *mut Self,
        __first: *mut *mut GenContext,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_9f6f(
            &raw mut (*this).__front_cap_ as *mut allocator<GenContext>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_9c88 {
    #[inline]
    pub unsafe fn __Cr___relocate_JsonValue_ptr_ref_usize_ref_usize_ref_4db06(
        this: *mut Self,
        __first: *mut *mut JsonValue,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_78e6(
            &raw mut (*this).__front_cap_ as *mut allocator<JsonValue>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_dd37 {
    #[inline]
    pub unsafe fn __relocate_OptionsBag_ptr_ref(
        this: *mut Self,
        __first: *mut *mut OptionsBag,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a757(
            &raw mut (*this).__front_cap_ as *mut allocator<OptionsBag>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_66af {
    #[inline]
    pub unsafe fn __relocate_WasmSignature_ptr_ref(
        this: *mut Self,
        __first: *mut *mut WasmSignature,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_30df(
            &raw mut (*this).__front_cap_ as *mut allocator<WasmSignature>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_b612 {
    #[inline]
    pub unsafe fn __Cr___relocate_pair_string_JsonValue_ptr_ref_usize_ref_usize_r_5c0c5(
        this: *mut Self,
        __first: *mut *mut pair_string_JsonValue,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3c60(
            &raw mut (*this).__front_cap_ as *mut allocator<pair_string_JsonValue>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_b7b8 {
    #[inline]
    pub unsafe fn __relocate_thread_ptr_ref(
        this: *mut Self,
        __first: *mut *mut thread,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_thread_thread_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<thread>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

/// `__split_buffer` is a contiguous array data structure. It may hold spare capacity at both ends of
/// the sequence. This allows for a `__split_buffer` to grow from both the front and the back without
/// relocating its contents until it runs out of room. This characteristic sets it apart from
/// `std::vector`, which only holds spare capacity at its end. As such, `__split_buffer` is useful
/// for implementing both `std::vector` and `std::deque`.
///
/// The sequence is stored as a contiguous chunk of memory delimited by the following "pointers" (`o` denotes
/// uninitialized memory and `x` denotes a valid object):
///
///     |oooooooooooooooooooxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxoooooooooooooooooooooooo|
///      ^                  ^                                    ^                       ^
///  __front_cap_        __begin_                              __end_               __back_cap_
///
/// The range [__front_cap_, __begin_) contains uninitialized memory. It is referred to as the "front spare capacity".
/// The range [__begin_, __end_) contains valid objects. It is referred to as the "valid range".
/// The range [__end_, __back_cap_) contains uninitialized memory. It is referred to as the "back spare capacity".
///
/// The layout of `__split_buffer` is determined by the `_Layout` template template parameter. This
/// `_Layout` allows the above pointers to be stored as different representations, such as integer
/// offsets. A layout class template must provide the following interface:
///
///    template<class _Tp, class _Allocator, class _Layout>
///    class __layout {
///    protected:
///      using value_type                     = _Tp;
///      using allocator_type                 = _Allocator;
///      using __alloc_traits                 = allocator_traits<allocator_type>;
///      using reference                      = value_type&;
///      using const_reference                = const value_type&;
///      using size_type                      = typename __alloc_traits::size_type;
///      using difference_type                = typename __alloc_traits::difference_type;
///      using pointer                        = typename __alloc_traits::pointer;
///      using const_pointer                  = typename __alloc_traits::const_pointer;
///      using iterator                       = pointer;
///      using const_iterator                 = const_pointer;
///      using __sentinel_type                = /* type that represents the layout's sentinel */;
///
///    public:
///      __layout() = default;
///      explicit __layout(const allocator_type&);
///
///      pointer __front_cap();
///      const_pointer __front_cap() const;
///
///      pointer begin();
///      const_pointer begin() const;
///
///      pointer end();
///      pointer end() const;
///
///      size_type size() const;
///      bool empty() const;
///      size_type capacity() const;
///
///      allocator_type& __get_allocator();
///      allocator_type const& __get_allocator() const;
///
///      __sentinel_type __raw_sentinel() const;
///      __sentinel_type __raw_capacity() const;
///
///      void __set_data(pointer);
///      void __set_valid_range(pointer __begin, pointer __end);
///      void __set_valid_range(pointer __begin, size_type __size);
///      void __set_sentinel(pointer __end);
///      void __set_sentinel(size_type __size);
///
///      void __set_capacity(size_type __capacity);
///      void __set_capacity(pointer __capacity);
///
///      size_type __front_spare() const;
///      size_type __back_spare() const;
///
///      reference back();
///      const_reference back() const;
///
///      template<class _OtherLayout>
///      void __swap_without_allocator(_OtherLayout&);
///      void swap(__layout&);
///
///      void __reset();
///      void __copy_without_alloc(__layout const&);
///    };
///
impl rt::Destroy for __Cr___split_buffer_03b59<GenReturnOverride_Accessor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<GenReturnOverride_Accessor>) {
        __Cr___split_buffer_03b59::<GenReturnOverride_Accessor>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<CodeGen_BooleanMethodCall_Candidate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<CodeGen_BooleanMethodCall_Candidate>) {
        __Cr___split_buffer_03b59::<CodeGen_BooleanMethodCall_Candidate>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<GenReturnOverride_Receiver> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<GenReturnOverride_Receiver>) {
        __Cr___split_buffer_03b59::<GenReturnOverride_Receiver>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const ViewInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const ViewInfo>) {
        __Cr___split_buffer_03b59::<*const ViewInfo>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const BuiltinGlobal> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const BuiltinGlobal>) {
        __Cr___split_buffer_03b59::<*const BuiltinGlobal>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const Component> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const Component>) {
        __Cr___split_buffer_03b59::<*const Component>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const KnownKey> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const KnownKey>) {
        __Cr___split_buffer_03b59::<*const KnownKey>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const PrivateName> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const PrivateName>) {
        __Cr___split_buffer_03b59::<*const PrivateName>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const Program> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const Program>) {
        __Cr___split_buffer_03b59::<*const Program>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const Variable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const Variable>) {
        __Cr___split_buffer_03b59::<*const Variable>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ExpressionSimplifier_Slot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ExpressionSimplifier_Slot>) {
        __Cr___split_buffer_03b59::<ExpressionSimplifier_Slot>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Hit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Hit>) {
        __Cr___split_buffer_03b59::<Hit>::__Cr_dtor_f48dd(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<HostObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<HostObject>) {
        __Cr___split_buffer_03b59::<HostObject>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Param> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Param>) {
        __Cr___split_buffer_03b59::<Param>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<RarityState_Entry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<RarityState_Entry>) {
        __Cr___split_buffer_03b59::<RarityState_Entry>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Rule> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Rule>) {
        __Cr___split_buffer_03b59::<Rule>::__Cr_dtor_77497(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ViewInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ViewInfo>) {
        __Cr___split_buffer_03b59::<ViewInfo>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmBuilder_Global> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmBuilder_Global>) {
        __Cr___split_buffer_03b59::<WasmBuilder_Global>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Builder_MemberSlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Builder_MemberSlot>) {
        __Cr___split_buffer_03b59::<Builder_MemberSlot>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Builder_Slot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Builder_Slot>) {
        __Cr___split_buffer_03b59::<Builder_Slot>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<BuiltinFunction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BuiltinFunction>) {
        __Cr___split_buffer_03b59::<BuiltinFunction>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<BuiltinGlobal> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BuiltinGlobal>) {
        __Cr___split_buffer_03b59::<BuiltinGlobal>::__Cr_dtor_ccbe8(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<BuiltinType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BuiltinType>) {
        __Cr___split_buffer_03b59::<BuiltinType>::__Cr_dtor_18c5b(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ClassMemberPlan_Member> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ClassMemberPlan_Member>) {
        __Cr___split_buffer_03b59::<ClassMemberPlan_Member>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<CoverageMap_Region> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<CoverageMap_Region>) {
        __Cr___split_buffer_03b59::<CoverageMap_Region>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<CoverageMap_WatchRun> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<CoverageMap_WatchRun>) {
        __Cr___split_buffer_03b59::<CoverageMap_WatchRun>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DiscoveredApi> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DiscoveredApi>) {
        __Cr___split_buffer_03b59::<DiscoveredApi>::__Cr_dtor_f9b14(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DiscoveredMember> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DiscoveredMember>) {
        __Cr___split_buffer_03b59::<DiscoveredMember>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<EnumList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<EnumList>) {
        __Cr___split_buffer_03b59::<EnumList>::__Cr_dtor_9cb0b(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Environment_DiscoveredSignatureEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Environment_DiscoveredSignatureEntry>) {
        __Cr___split_buffer_03b59::<Environment_DiscoveredSignatureEntry>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ExploreArg> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ExploreArg>) {
        __Cr___split_buffer_03b59::<ExploreArg>::__Cr_dtor_8845b(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ExploreProbe> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ExploreProbe>) {
        __Cr___split_buffer_03b59::<ExploreProbe>::__Cr_dtor_8f529(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Fuzzer_TargetFlagEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Fuzzer_TargetFlagEntry>) {
        __Cr___split_buffer_03b59::<Fuzzer_TargetFlagEntry>::__Cr_dtor_d5756(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<GenContext> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<GenContext>) {
        __Cr___split_buffer_03b59::<GenContext>::__Cr_dtor_ad02a(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Generator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Generator>) {
        __Cr___split_buffer_03b59::<*mut Generator>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<JsonValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<JsonValue>) {
        __Cr___split_buffer_03b59::<JsonValue>::__Cr_dtor_4374b(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<KnownKey> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<KnownKey>) {
        __Cr___split_buffer_03b59::<KnownKey>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Mutator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Mutator>) {
        __Cr___split_buffer_03b59::<*mut Mutator>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<OptionsBag> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<OptionsBag>) {
        __Cr___split_buffer_03b59::<OptionsBag>::__Cr_dtor_43993(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<PrivateName> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<PrivateName>) {
        __Cr___split_buffer_03b59::<PrivateName>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Reducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Reducer>) {
        __Cr___split_buffer_03b59::<*mut Reducer>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Tunable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Tunable>) {
        __Cr___split_buffer_03b59::<*mut Tunable>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Variable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Variable>) {
        __Cr___split_buffer_03b59::<Variable>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmSignature> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmSignature>) {
        __Cr___split_buffer_03b59::<WasmSignature>::__Cr_dtor_fca19(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Arena_Destructor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Arena_Destructor>) {
        __Cr___split_buffer_03b59::<Arena_Destructor>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Arena_Segment> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Arena_Segment>) {
        __Cr___split_buffer_03b59::<Arena_Segment>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut Binding> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut Binding>) {
        __Cr___split_buffer_1b0b7::<*mut Binding>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Binding> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Binding>) {
        __Cr___split_buffer_03b59::<*mut Binding>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Expression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Expression>) {
        __Cr___split_buffer_03b59::<*mut Expression>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Identifier> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Identifier>) {
        __Cr___split_buffer_03b59::<*mut Identifier>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Node>) {
        __Cr___split_buffer_03b59::<*mut Node>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<NodeSpan> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<NodeSpan>) {
        __Cr___split_buffer_03b59::<NodeSpan>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Parser_FunctionState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Parser_FunctionState>) {
        __Cr___split_buffer_03b59::<Parser_FunctionState>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut Scope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut Scope>) {
        __Cr___split_buffer_1b0b7::<*mut Scope>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Scope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Scope>) {
        __Cr___split_buffer_03b59::<*mut Scope>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ScopeBuilder_AnnexBFunction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ScopeBuilder_AnnexBFunction>) {
        __Cr___split_buffer_03b59::<ScopeBuilder_AnnexBFunction>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ScopeBuilder_PendingReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ScopeBuilder_PendingReference>) {
        __Cr___split_buffer_03b59::<ScopeBuilder_PendingReference>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Statement> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Statement>) {
        __Cr___split_buffer_03b59::<*mut Statement>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut SwitchCase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut SwitchCase>) {
        __Cr___split_buffer_03b59::<*mut SwitchCase>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut TemplateElement> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut TemplateElement>) {
        __Cr___split_buffer_03b59::<*mut TemplateElement>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut VariableDeclarator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut VariableDeclarator>) {
        __Cr___split_buffer_03b59::<*mut VariableDeclarator>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_c31a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_c31a) { __split_buffer_c31a::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __split_buffer_51ae {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_51ae) { __split_buffer_51ae::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_string_JsonValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_string_JsonValue>) {
        __Cr___split_buffer_03b59::<pair_string_JsonValue>::__Cr_dtor_08971(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_string_view_bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_string_view_bool>) {
        __Cr___split_buffer_03b59::<pair_string_view_bool>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_const_string_view_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_const_string_view_i32>) {
        __Cr___split_buffer_03b59::<pair_const_string_view_i32>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_string_view_Expression_ptr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_string_view_Expression_ptr>) {
        __Cr___split_buffer_03b59::<pair_string_view_Expression_ptr>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_pair_u32_f64_9e20 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_pair_u32_f64_9e20) {
        __split_buffer_pair_u32_f64_9e20::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_ProgramPtr_bd7f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_ProgramPtr_bd7f) {
        __split_buffer_ProgramPtr_bd7f::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<thread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<thread>) {
        __Cr___split_buffer_03b59::<thread>::__Cr_dtor_a0ebc(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_Generator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_Generator>) {
        __Cr___split_buffer_03b59::<unique_ptr_Generator>::__Cr_dtor_425b0(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_Mutator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_Mutator>) {
        __Cr___split_buffer_03b59::<unique_ptr_Mutator>::__Cr_dtor_90c0a(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_Reducer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_Reducer>) {
        __Cr___split_buffer_03b59::<unique_ptr_Reducer>::__Cr_dtor_4507a(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_Worker> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_Worker>) {
        __Cr___split_buffer_03b59::<unique_ptr_Worker>::__Cr_dtor_48f73(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut vector_ArgSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut vector_ArgSpec>) {
        __Cr___split_buffer_1b0b7::<*mut vector_ArgSpec>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_vector_Expression_ptr_1a37f> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_vector_Expression_ptr_1a37f>) {
        __Cr___split_buffer_03b59::<__Cr_vector_Expression_ptr_1a37f>::__Cr_dtor_625b7(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut __Cr_vector_Statement_ptr_35b77> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut __Cr_vector_Statement_ptr_35b77>) {
        __Cr___split_buffer_03b59::<*mut __Cr_vector_Statement_ptr_35b77>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_vector_Statement_ptr_35b77> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_vector_Statement_ptr_35b77>) {
        __Cr___split_buffer_03b59::<__Cr_vector_Statement_ptr_35b77>::__Cr_dtor_625b7(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<vector_ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<vector_ElementOfImplCorpusType>) {
        __Cr___split_buffer_03b59::<vector_ElementOfImplCorpusType>::__Cr_dtor_625b7(this)
    }
}

impl __Cr___split_buffer_03b59<Hit> {
    #[inline]
    pub unsafe fn __Cr_clear_30cd2(this: *mut Self) {
        Self::__destruct_at_end_Hit_ptr(
            this,
            __split_buffer_size_layout_54be::begin(this as *mut __split_buffer_size_layout_54be),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Hit_ptr(this: *mut Self, __new_last: *mut Hit) {
        Self::__destruct_at_end_Hit_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Hit_ptr_false_type(
        this: *mut Self,
        __new_last: *mut Hit,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_54be::end(this as *mut __split_buffer_size_layout_54be);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Hit>>::destroy_Hit_0(
                *__split_buffer_size_layout_54be::__get_allocator(this as *mut __split_buffer_size_layout_54be),
                end,
            );
        }
        __split_buffer_size_layout_54be::__set_sentinel(this as *mut __split_buffer_size_layout_54be, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f48dd(this: *mut Self) {
        Self::__Cr_clear_30cd2(this);
        if !__split_buffer_size_layout_54be::__front_cap(this as *mut __split_buffer_size_layout_54be).is_null() {
            allocator_traits::<allocator<Hit>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_54be::__get_allocator(this as *mut __split_buffer_size_layout_54be),
                __split_buffer_size_layout_54be::__front_cap(this as *mut __split_buffer_size_layout_54be),
                __split_buffer_size_layout_54be::capacity(this as *const __split_buffer_size_layout_54be),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<Rule> {
    #[inline]
    pub unsafe fn __Cr_clear_21fb3(this: *mut Self) {
        Self::__destruct_at_end_Rule_ptr(
            this,
            __split_buffer_size_layout_adc0::begin(this as *mut __split_buffer_size_layout_adc0),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Rule_ptr(this: *mut Self, __new_last: *mut Rule) {
        Self::__destruct_at_end_Rule_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Rule_ptr_false_type(
        this: *mut Self,
        __new_last: *mut Rule,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_adc0::end(this as *mut __split_buffer_size_layout_adc0);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Rule>>::destroy_Rule_0(
                *__split_buffer_size_layout_adc0::__get_allocator(this as *mut __split_buffer_size_layout_adc0),
                end,
            );
        }
        __split_buffer_size_layout_adc0::__set_sentinel(this as *mut __split_buffer_size_layout_adc0, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_77497(this: *mut Self) {
        Self::__Cr_clear_21fb3(this);
        if !__split_buffer_size_layout_adc0::__front_cap(this as *mut __split_buffer_size_layout_adc0).is_null() {
            allocator_traits::<allocator<Rule>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_adc0::__get_allocator(this as *mut __split_buffer_size_layout_adc0),
                __split_buffer_size_layout_adc0::__front_cap(this as *mut __split_buffer_size_layout_adc0),
                __split_buffer_size_layout_adc0::capacity(this as *const __split_buffer_size_layout_adc0),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<BuiltinGlobal> {
    #[inline]
    pub unsafe fn __Cr_clear_f283c(this: *mut Self) {
        Self::__destruct_at_end_BuiltinGlobal_ptr(
            this,
            __split_buffer_size_layout_ac33::begin(this as *mut __split_buffer_size_layout_ac33),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BuiltinGlobal_ptr(this: *mut Self, __new_last: *mut BuiltinGlobal) {
        Self::__destruct_at_end_BuiltinGlobal_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BuiltinGlobal_ptr_false_type(
        this: *mut Self,
        __new_last: *mut BuiltinGlobal,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_ac33::end(this as *mut __split_buffer_size_layout_ac33);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<BuiltinGlobal>>::destroy_BuiltinGlobal_0(
                *__split_buffer_size_layout_ac33::__get_allocator(this as *mut __split_buffer_size_layout_ac33),
                end,
            );
        }
        __split_buffer_size_layout_ac33::__set_sentinel(this as *mut __split_buffer_size_layout_ac33, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ccbe8(this: *mut Self) {
        Self::__Cr_clear_f283c(this);
        if !__split_buffer_size_layout_ac33::__front_cap(this as *mut __split_buffer_size_layout_ac33).is_null() {
            allocator_traits::<allocator<BuiltinGlobal>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_ac33::__get_allocator(this as *mut __split_buffer_size_layout_ac33),
                __split_buffer_size_layout_ac33::__front_cap(this as *mut __split_buffer_size_layout_ac33),
                __split_buffer_size_layout_ac33::capacity(this as *const __split_buffer_size_layout_ac33),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<BuiltinType> {
    #[inline]
    pub unsafe fn __Cr_clear_e656d(this: *mut Self) {
        Self::__destruct_at_end_BuiltinType_ptr(
            this,
            __split_buffer_size_layout_7f9a::begin(this as *mut __split_buffer_size_layout_7f9a),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BuiltinType_ptr(this: *mut Self, __new_last: *mut BuiltinType) {
        Self::__destruct_at_end_BuiltinType_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BuiltinType_ptr_false_type(
        this: *mut Self,
        __new_last: *mut BuiltinType,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_7f9a::end(this as *mut __split_buffer_size_layout_7f9a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<BuiltinType>>::destroy_BuiltinType_0(
                *__split_buffer_size_layout_7f9a::__get_allocator(this as *mut __split_buffer_size_layout_7f9a),
                end,
            );
        }
        __split_buffer_size_layout_7f9a::__set_sentinel(this as *mut __split_buffer_size_layout_7f9a, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_18c5b(this: *mut Self) {
        Self::__Cr_clear_e656d(this);
        if !__split_buffer_size_layout_7f9a::__front_cap(this as *mut __split_buffer_size_layout_7f9a).is_null() {
            allocator_traits::<allocator<BuiltinType>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_7f9a::__get_allocator(this as *mut __split_buffer_size_layout_7f9a),
                __split_buffer_size_layout_7f9a::__front_cap(this as *mut __split_buffer_size_layout_7f9a),
                __split_buffer_size_layout_7f9a::capacity(this as *const __split_buffer_size_layout_7f9a),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<DiscoveredApi> {
    #[inline]
    pub unsafe fn __Cr_clear_387d2(this: *mut Self) {
        Self::__destruct_at_end_DiscoveredApi_ptr(
            this,
            __split_buffer_size_layout_5f45::begin(this as *mut __split_buffer_size_layout_5f45),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_DiscoveredApi_ptr(this: *mut Self, __new_last: *mut DiscoveredApi) {
        Self::__destruct_at_end_DiscoveredApi_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_DiscoveredApi_ptr_false_type(
        this: *mut Self,
        __new_last: *mut DiscoveredApi,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_5f45::end(this as *mut __split_buffer_size_layout_5f45);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<DiscoveredApi>>::destroy_DiscoveredApi_0(
                *__split_buffer_size_layout_5f45::__get_allocator(this as *mut __split_buffer_size_layout_5f45),
                end,
            );
        }
        __split_buffer_size_layout_5f45::__set_sentinel(this as *mut __split_buffer_size_layout_5f45, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f9b14(this: *mut Self) {
        Self::__Cr_clear_387d2(this);
        if !__split_buffer_size_layout_5f45::__front_cap(this as *mut __split_buffer_size_layout_5f45).is_null() {
            allocator_traits::<allocator<DiscoveredApi>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_5f45::__get_allocator(this as *mut __split_buffer_size_layout_5f45),
                __split_buffer_size_layout_5f45::__front_cap(this as *mut __split_buffer_size_layout_5f45),
                __split_buffer_size_layout_5f45::capacity(this as *const __split_buffer_size_layout_5f45),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<EnumList> {
    #[inline]
    pub unsafe fn __Cr_clear_00d8c(this: *mut Self) {
        Self::__destruct_at_end_EnumList_ptr(
            this,
            __split_buffer_size_layout_fee3::begin(this as *mut __split_buffer_size_layout_fee3),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_EnumList_ptr(this: *mut Self, __new_last: *mut EnumList) {
        Self::__destruct_at_end_EnumList_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_EnumList_ptr_false_type(
        this: *mut Self,
        __new_last: *mut EnumList,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_fee3::end(this as *mut __split_buffer_size_layout_fee3);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<EnumList>>::destroy_EnumList_0(
                *__split_buffer_size_layout_fee3::__get_allocator(this as *mut __split_buffer_size_layout_fee3),
                end,
            );
        }
        __split_buffer_size_layout_fee3::__set_sentinel(this as *mut __split_buffer_size_layout_fee3, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9cb0b(this: *mut Self) {
        Self::__Cr_clear_00d8c(this);
        if !__split_buffer_size_layout_fee3::__front_cap(this as *mut __split_buffer_size_layout_fee3).is_null() {
            allocator_traits::<allocator<EnumList>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_fee3::__get_allocator(this as *mut __split_buffer_size_layout_fee3),
                __split_buffer_size_layout_fee3::__front_cap(this as *mut __split_buffer_size_layout_fee3),
                __split_buffer_size_layout_fee3::capacity(this as *const __split_buffer_size_layout_fee3),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<ExploreArg> {
    #[inline]
    pub unsafe fn __Cr_clear_131bf(this: *mut Self) {
        Self::__destruct_at_end_ExploreArg_ptr(
            this,
            __split_buffer_size_layout_6685::begin(this as *mut __split_buffer_size_layout_6685),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ExploreArg_ptr(this: *mut Self, __new_last: *mut ExploreArg) {
        Self::__destruct_at_end_ExploreArg_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ExploreArg_ptr_false_type(
        this: *mut Self,
        __new_last: *mut ExploreArg,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_6685::end(this as *mut __split_buffer_size_layout_6685);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<ExploreArg>>::destroy_ExploreArg_0(
                *__split_buffer_size_layout_6685::__get_allocator(this as *mut __split_buffer_size_layout_6685),
                end,
            );
        }
        __split_buffer_size_layout_6685::__set_sentinel(this as *mut __split_buffer_size_layout_6685, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8845b(this: *mut Self) {
        Self::__Cr_clear_131bf(this);
        if !__split_buffer_size_layout_6685::__front_cap(this as *mut __split_buffer_size_layout_6685).is_null() {
            allocator_traits::<allocator<ExploreArg>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_6685::__get_allocator(this as *mut __split_buffer_size_layout_6685),
                __split_buffer_size_layout_6685::__front_cap(this as *mut __split_buffer_size_layout_6685),
                __split_buffer_size_layout_6685::capacity(this as *const __split_buffer_size_layout_6685),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<ExploreProbe> {
    #[inline]
    pub unsafe fn __Cr_clear_10368(this: *mut Self) {
        Self::__destruct_at_end_ExploreProbe_ptr(
            this,
            __split_buffer_size_layout_42d0::begin(this as *mut __split_buffer_size_layout_42d0),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ExploreProbe_ptr(this: *mut Self, __new_last: *mut ExploreProbe) {
        Self::__destruct_at_end_ExploreProbe_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ExploreProbe_ptr_false_type(
        this: *mut Self,
        __new_last: *mut ExploreProbe,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_42d0::end(this as *mut __split_buffer_size_layout_42d0);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<ExploreProbe>>::destroy_ExploreProbe_0(
                *__split_buffer_size_layout_42d0::__get_allocator(this as *mut __split_buffer_size_layout_42d0),
                end,
            );
        }
        __split_buffer_size_layout_42d0::__set_sentinel(this as *mut __split_buffer_size_layout_42d0, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8f529(this: *mut Self) {
        Self::__Cr_clear_10368(this);
        if !__split_buffer_size_layout_42d0::__front_cap(this as *mut __split_buffer_size_layout_42d0).is_null() {
            allocator_traits::<allocator<ExploreProbe>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_42d0::__get_allocator(this as *mut __split_buffer_size_layout_42d0),
                __split_buffer_size_layout_42d0::__front_cap(this as *mut __split_buffer_size_layout_42d0),
                __split_buffer_size_layout_42d0::capacity(this as *const __split_buffer_size_layout_42d0),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<Fuzzer_TargetFlagEntry> {
    #[inline]
    pub unsafe fn __Cr_clear_7b23c(this: *mut Self) {
        Self::__destruct_at_end_TargetFlagEntry_ptr(
            this,
            __split_buffer_size_layout_750e::begin(this as *mut __split_buffer_size_layout_750e),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_TargetFlagEntry_ptr(this: *mut Self, __new_last: *mut Fuzzer_TargetFlagEntry) {
        Self::__destruct_at_end_TargetFlagEntry_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_TargetFlagEntry_ptr_false_type(
        this: *mut Self,
        __new_last: *mut Fuzzer_TargetFlagEntry,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_750e::end(this as *mut __split_buffer_size_layout_750e);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Fuzzer_TargetFlagEntry>>::destroy_TargetFlagEntry_0(
                *__split_buffer_size_layout_750e::__get_allocator(this as *mut __split_buffer_size_layout_750e),
                end,
            );
        }
        __split_buffer_size_layout_750e::__set_sentinel(this as *mut __split_buffer_size_layout_750e, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d5756(this: *mut Self) {
        Self::__Cr_clear_7b23c(this);
        if !__split_buffer_size_layout_750e::__front_cap(this as *mut __split_buffer_size_layout_750e).is_null() {
            allocator_traits::<allocator<Fuzzer_TargetFlagEntry>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_750e::__get_allocator(this as *mut __split_buffer_size_layout_750e),
                __split_buffer_size_layout_750e::__front_cap(this as *mut __split_buffer_size_layout_750e),
                __split_buffer_size_layout_750e::capacity(this as *const __split_buffer_size_layout_750e),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<GenContext> {
    #[inline]
    pub unsafe fn __Cr_clear_2bf54(this: *mut Self) {
        Self::__destruct_at_end_GenContext_ptr(
            this,
            __split_buffer_size_layout_4347::begin(this as *mut __split_buffer_size_layout_4347),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_GenContext_ptr(this: *mut Self, __new_last: *mut GenContext) {
        Self::__destruct_at_end_GenContext_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_GenContext_ptr_false_type(
        this: *mut Self,
        __new_last: *mut GenContext,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_4347::end(this as *mut __split_buffer_size_layout_4347);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<GenContext>>::destroy_GenContext_0(
                *__split_buffer_size_layout_4347::__get_allocator(this as *mut __split_buffer_size_layout_4347),
                end,
            );
        }
        __split_buffer_size_layout_4347::__set_sentinel(this as *mut __split_buffer_size_layout_4347, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ad02a(this: *mut Self) {
        Self::__Cr_clear_2bf54(this);
        if !__split_buffer_size_layout_4347::__front_cap(this as *mut __split_buffer_size_layout_4347).is_null() {
            allocator_traits::<allocator<GenContext>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_4347::__get_allocator(this as *mut __split_buffer_size_layout_4347),
                __split_buffer_size_layout_4347::__front_cap(this as *mut __split_buffer_size_layout_4347),
                __split_buffer_size_layout_4347::capacity(this as *const __split_buffer_size_layout_4347),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<JsonValue> {
    #[inline]
    pub unsafe fn __Cr_clear_dbb85(this: *mut Self) {
        Self::__Cr___destruct_at_end_JsonValue_ptr_315b6(
            this,
            __split_buffer_size_layout_9c88::begin(this as *mut __split_buffer_size_layout_9c88),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_JsonValue_ptr_315b6(this: *mut Self, __new_last: *mut JsonValue) {
        Self::__Cr___destruct_at_end_JsonValue_ptr_false_type_7f1ac(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_JsonValue_ptr_false_type_7f1ac(
        this: *mut Self,
        __new_last: *mut JsonValue,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_9c88::end(this as *mut __split_buffer_size_layout_9c88);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<JsonValue>>::__Cr_destroy_JsonValue_0_allocator_JsonValue_ref_JsonValue_ptr_372_4b006(*__split_buffer_size_layout_9c88::__get_allocator(this as *mut __split_buffer_size_layout_9c88), end);
        }
        __split_buffer_size_layout_9c88::__set_sentinel(this as *mut __split_buffer_size_layout_9c88, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4374b(this: *mut Self) {
        Self::__Cr_clear_dbb85(this);
        if !__split_buffer_size_layout_9c88::__front_cap(this as *mut __split_buffer_size_layout_9c88).is_null() {
            allocator_traits::<allocator<JsonValue>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_9c88::__get_allocator(this as *mut __split_buffer_size_layout_9c88),
                __split_buffer_size_layout_9c88::__front_cap(this as *mut __split_buffer_size_layout_9c88),
                __split_buffer_size_layout_9c88::capacity(this as *const __split_buffer_size_layout_9c88),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<OptionsBag> {
    #[inline]
    pub unsafe fn __Cr_clear_f6445(this: *mut Self) {
        Self::__destruct_at_end_OptionsBag_ptr(
            this,
            __split_buffer_size_layout_dd37::begin(this as *mut __split_buffer_size_layout_dd37),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_OptionsBag_ptr(this: *mut Self, __new_last: *mut OptionsBag) {
        Self::__destruct_at_end_OptionsBag_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_OptionsBag_ptr_false_type(
        this: *mut Self,
        __new_last: *mut OptionsBag,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_dd37::end(this as *mut __split_buffer_size_layout_dd37);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<OptionsBag>>::destroy_OptionsBag_0(
                *__split_buffer_size_layout_dd37::__get_allocator(this as *mut __split_buffer_size_layout_dd37),
                end,
            );
        }
        __split_buffer_size_layout_dd37::__set_sentinel(this as *mut __split_buffer_size_layout_dd37, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_43993(this: *mut Self) {
        Self::__Cr_clear_f6445(this);
        if !__split_buffer_size_layout_dd37::__front_cap(this as *mut __split_buffer_size_layout_dd37).is_null() {
            allocator_traits::<allocator<OptionsBag>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_dd37::__get_allocator(this as *mut __split_buffer_size_layout_dd37),
                __split_buffer_size_layout_dd37::__front_cap(this as *mut __split_buffer_size_layout_dd37),
                __split_buffer_size_layout_dd37::capacity(this as *const __split_buffer_size_layout_dd37),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<WasmSignature> {
    #[inline]
    pub unsafe fn __Cr_clear_c5408(this: *mut Self) {
        Self::__destruct_at_end_WasmSignature_ptr(
            this,
            __split_buffer_size_layout_66af::begin(this as *mut __split_buffer_size_layout_66af),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_WasmSignature_ptr(this: *mut Self, __new_last: *mut WasmSignature) {
        Self::__destruct_at_end_WasmSignature_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_WasmSignature_ptr_false_type(
        this: *mut Self,
        __new_last: *mut WasmSignature,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_66af::end(this as *mut __split_buffer_size_layout_66af);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<WasmSignature>>::destroy_WasmSignature_0(
                *__split_buffer_size_layout_66af::__get_allocator(this as *mut __split_buffer_size_layout_66af),
                end,
            );
        }
        __split_buffer_size_layout_66af::__set_sentinel(this as *mut __split_buffer_size_layout_66af, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fca19(this: *mut Self) {
        Self::__Cr_clear_c5408(this);
        if !__split_buffer_size_layout_66af::__front_cap(this as *mut __split_buffer_size_layout_66af).is_null() {
            allocator_traits::<allocator<WasmSignature>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_66af::__get_allocator(this as *mut __split_buffer_size_layout_66af),
                __split_buffer_size_layout_66af::__front_cap(this as *mut __split_buffer_size_layout_66af),
                __split_buffer_size_layout_66af::capacity(this as *const __split_buffer_size_layout_66af),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<pair_string_JsonValue> {
    #[inline]
    pub unsafe fn __Cr_clear_3bcf2(this: *mut Self) {
        Self::__Cr___destruct_at_end_pair_string_JsonValue_ptr_d9d1c(
            this,
            __split_buffer_size_layout_b612::begin(this as *mut __split_buffer_size_layout_b612),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_pair_string_JsonValue_ptr_d9d1c(
        this: *mut Self,
        __new_last: *mut pair_string_JsonValue,
    ) {
        Self::__Cr___destruct_at_end_pair_string_JsonValue_ptr_false_type_49e10(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_pair_string_JsonValue_ptr_false_type_49e10(
        this: *mut Self,
        __new_last: *mut pair_string_JsonValue,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_b612::end(this as *mut __split_buffer_size_layout_b612);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair_string_JsonValue>>::destroy_pair_string_JsonValue_0(
                *__split_buffer_size_layout_b612::__get_allocator(this as *mut __split_buffer_size_layout_b612),
                end,
            );
        }
        __split_buffer_size_layout_b612::__set_sentinel(this as *mut __split_buffer_size_layout_b612, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_08971(this: *mut Self) {
        Self::__Cr_clear_3bcf2(this);
        if !__split_buffer_size_layout_b612::__front_cap(this as *mut __split_buffer_size_layout_b612).is_null() {
            allocator_traits::<allocator<pair_string_JsonValue>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_b612::__get_allocator(this as *mut __split_buffer_size_layout_b612),
                __split_buffer_size_layout_b612::__front_cap(this as *mut __split_buffer_size_layout_b612),
                __split_buffer_size_layout_b612::capacity(this as *const __split_buffer_size_layout_b612),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<thread> {
    #[inline]
    pub unsafe fn __Cr_clear_e72c6(this: *mut Self) {
        Self::__destruct_at_end_thread_ptr(
            this,
            __split_buffer_size_layout_b7b8::begin(this as *mut __split_buffer_size_layout_b7b8),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_thread_ptr(this: *mut Self, __new_last: *mut thread) {
        Self::__destruct_at_end_thread_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_thread_ptr_false_type(
        this: *mut Self,
        __new_last: *mut thread,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_b7b8::end(this as *mut __split_buffer_size_layout_b7b8);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<thread>>::destroy_thread_0(
                *__split_buffer_size_layout_b7b8::__get_allocator(this as *mut __split_buffer_size_layout_b7b8),
                end,
            );
        }
        __split_buffer_size_layout_b7b8::__set_sentinel(this as *mut __split_buffer_size_layout_b7b8, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a0ebc(this: *mut Self) {
        Self::__Cr_clear_e72c6(this);
        if !__split_buffer_size_layout_b7b8::__front_cap(this as *mut __split_buffer_size_layout_b7b8).is_null() {
            allocator_traits::<allocator<thread>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_b7b8::__get_allocator(this as *mut __split_buffer_size_layout_b7b8),
                __split_buffer_size_layout_b7b8::__front_cap(this as *mut __split_buffer_size_layout_b7b8),
                __split_buffer_size_layout_b7b8::capacity(this as *const __split_buffer_size_layout_b7b8),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_Generator> {
    #[inline]
    pub unsafe fn __Cr_clear_29b4d(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Generator_ptr(
            this,
            __split_buffer_size_layout_29ac::begin(this as *mut __split_buffer_size_layout_29ac),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Generator_ptr(this: *mut Self, __new_last: *mut unique_ptr_Generator) {
        Self::__destruct_at_end_unique_ptr_Generator_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Generator_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Generator,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_29ac::end(this as *mut __split_buffer_size_layout_29ac);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_Generator>>::destroy_unique_ptr_Generator_0(
                *__split_buffer_size_layout_29ac::__get_allocator(this as *mut __split_buffer_size_layout_29ac),
                end,
            );
        }
        __split_buffer_size_layout_29ac::__set_sentinel(this as *mut __split_buffer_size_layout_29ac, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_425b0(this: *mut Self) {
        Self::__Cr_clear_29b4d(this);
        if !__split_buffer_size_layout_29ac::__front_cap(this as *mut __split_buffer_size_layout_29ac).is_null() {
            allocator_traits::<allocator<unique_ptr_Generator>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_29ac::__get_allocator(this as *mut __split_buffer_size_layout_29ac),
                __split_buffer_size_layout_29ac::__front_cap(this as *mut __split_buffer_size_layout_29ac),
                __split_buffer_size_layout_29ac::capacity(this as *const __split_buffer_size_layout_29ac),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_Mutator> {
    #[inline]
    pub unsafe fn __Cr_clear_277ef(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Mutator_ptr(
            this,
            __Cr___split_buffer_size_layout_e771_9e771::begin(this as *mut __Cr___split_buffer_size_layout_e771_9e771),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Mutator_ptr(this: *mut Self, __new_last: *mut unique_ptr_Mutator) {
        Self::__destruct_at_end_unique_ptr_Mutator_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Mutator_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Mutator,
        p2: integral_constant<bool>,
    ) {
        let mut end =
            __Cr___split_buffer_size_layout_e771_9e771::end(this as *mut __Cr___split_buffer_size_layout_e771_9e771);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_Mutator>>::destroy_unique_ptr_Mutator_0(
                *__Cr___split_buffer_size_layout_e771_9e771::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_e771_9e771,
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_e771_9e771::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_e771_9e771,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_90c0a(this: *mut Self) {
        Self::__Cr_clear_277ef(this);
        if !__Cr___split_buffer_size_layout_e771_9e771::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_e771_9e771,
        )
        .is_null()
        {
            allocator_traits::<allocator<unique_ptr_Mutator>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_size_layout_e771_9e771::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_e771_9e771,
                ),
                __Cr___split_buffer_size_layout_e771_9e771::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_e771_9e771,
                ),
                __Cr___split_buffer_size_layout_e771_9e771::capacity(
                    this as *const __Cr___split_buffer_size_layout_e771_9e771,
                ),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_Reducer> {
    #[inline]
    pub unsafe fn __Cr_clear_f3b39(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Reducer_ptr(
            this,
            __split_buffer_size_layout_2a23::begin(this as *mut __split_buffer_size_layout_2a23),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Reducer_ptr(this: *mut Self, __new_last: *mut unique_ptr_Reducer) {
        Self::__destruct_at_end_unique_ptr_Reducer_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Reducer_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Reducer,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_2a23::end(this as *mut __split_buffer_size_layout_2a23);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_Reducer>>::destroy_unique_ptr_Reducer_0(
                *__split_buffer_size_layout_2a23::__get_allocator(this as *mut __split_buffer_size_layout_2a23),
                end,
            );
        }
        __split_buffer_size_layout_2a23::__set_sentinel(this as *mut __split_buffer_size_layout_2a23, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4507a(this: *mut Self) {
        Self::__Cr_clear_f3b39(this);
        if !__split_buffer_size_layout_2a23::__front_cap(this as *mut __split_buffer_size_layout_2a23).is_null() {
            allocator_traits::<allocator<unique_ptr_Reducer>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_2a23::__get_allocator(this as *mut __split_buffer_size_layout_2a23),
                __split_buffer_size_layout_2a23::__front_cap(this as *mut __split_buffer_size_layout_2a23),
                __split_buffer_size_layout_2a23::capacity(this as *const __split_buffer_size_layout_2a23),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_Worker> {
    #[inline]
    pub unsafe fn __Cr_clear_38509(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Worker_ptr(
            this,
            __split_buffer_size_layout_c8be::begin(this as *mut __split_buffer_size_layout_c8be),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Worker_ptr(this: *mut Self, __new_last: *mut unique_ptr_Worker) {
        Self::__destruct_at_end_unique_ptr_Worker_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Worker_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Worker,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_c8be::end(this as *mut __split_buffer_size_layout_c8be);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_Worker>>::destroy_unique_ptr_Worker_0(
                *__split_buffer_size_layout_c8be::__get_allocator(this as *mut __split_buffer_size_layout_c8be),
                end,
            );
        }
        __split_buffer_size_layout_c8be::__set_sentinel(this as *mut __split_buffer_size_layout_c8be, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_48f73(this: *mut Self) {
        Self::__Cr_clear_38509(this);
        if !__split_buffer_size_layout_c8be::__front_cap(this as *mut __split_buffer_size_layout_c8be).is_null() {
            allocator_traits::<allocator<unique_ptr_Worker>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_c8be::__get_allocator(this as *mut __split_buffer_size_layout_c8be),
                __split_buffer_size_layout_c8be::__front_cap(this as *mut __split_buffer_size_layout_c8be),
                __split_buffer_size_layout_c8be::capacity(this as *const __split_buffer_size_layout_c8be),
            );
        }
    }
}

impl rt::Destroy for __split_buffer_Variable_e2cb__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Variable_e2cb__ConstructTransaction) {
        __split_buffer_Variable_e2cb__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_Binding_ptr_da25__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Binding_ptr_da25__ConstructTransaction) {
        __split_buffer_Binding_ptr_da25__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_Binding_ptr_04d1__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Binding_ptr_04d1__ConstructTransaction) {
        __split_buffer_Binding_ptr_04d1__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_Expression_ptr_fe4e__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Expression_ptr_fe4e__ConstructTransaction) {
        __split_buffer_Expression_ptr_fe4e__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_Node_ptr_19c8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Node_ptr_19c8__ConstructTransaction) {
        __split_buffer_Node_ptr_19c8__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_Scope_ptr_1b29__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Scope_ptr_1b29__ConstructTransaction) {
        __split_buffer_Scope_ptr_1b29__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_Scope_ptr_f980__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Scope_ptr_f980__ConstructTransaction) {
        __split_buffer_Scope_ptr_f980__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_Statement_ptr_0980__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Statement_ptr_0980__ConstructTransaction) {
        __split_buffer_Statement_ptr_0980__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_SwitchCase_ptr_0ac0__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SwitchCase_ptr_0ac0__ConstructTransaction) {
        __split_buffer_SwitchCase_ptr_0ac0__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_90fa__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_90fa__ConstructTransaction) {
        __split_buffer_90fa__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_055f__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_055f__ConstructTransaction) {
        __split_buffer_055f__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_usize_3b9e__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_usize_3b9e__ConstructTransaction) {
        __split_buffer_usize_3b9e__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl __split_buffer_usize_3b9e {
    #[inline]
    pub unsafe fn __construct_at_end_move_iterator_usize_ptr_0(
        this: *mut Self,
        __first: move_iterator<*mut usize>,
        __last: move_iterator<*mut usize>,
    ) {
        Self::__construct_at_end_with_size_move_iterator_usize_ptr(
            this,
            __first,
            __Cr_distance_T_T_73_400bf::<usize>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_usize_ptr(
        this: *mut Self,
        mut __first: move_iterator<*mut usize>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_usize_3b9e__ConstructTransaction::new(
            this,
            __Cr___split_buffer_size_layout_1fc79::<Self, usize>::end(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
            ),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<usize>>::__Cr_construct_T_T_T_361_17111::<allocator<usize>, usize>(
                *__Cr___split_buffer_size_layout_1fc79::<Self, usize>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
                ),
                tx.__pos_,
                *move_iterator::<*mut usize>::__Cr_op_deref_const_990fd(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<*mut usize>::__Cr_op_inc_4a153(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn emplace_back_usize_ref(this: *mut Self, __args: *const usize) {
        let mut end = __Cr___split_buffer_size_layout_1fc79::<Self, usize>::end(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
        );
        if __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__back_spare(
            this as *const __Cr___split_buffer_size_layout_1fc79<Self, usize>,
        ) == 0
        {
            if __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__front_spare(
                this as *const __Cr___split_buffer_size_layout_1fc79<Self, usize>,
            ) > 0
            {
                let mut d = __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__front_spare(
                    this as *const __Cr___split_buffer_size_layout_1fc79<Self, usize>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = __Cr_move__T_T_T_118_aa873::<usize>(
                    __Cr___split_buffer_size_layout_1fc79::<Self, usize>::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
                    ),
                    end,
                    __Cr___split_buffer_size_layout_1fc79::<Self, usize>::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__set_valid_range(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
                    __Cr___split_buffer_size_layout_1fc79::<Self, usize>::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__Cr___split_buffer_size_layout_1fc79::<Self, usize>::capacity(
                        this as *const __Cr___split_buffer_size_layout_1fc79<Self, usize>,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_allocator_usize_ref_0f961(
                    t,
                    c,
                    c / 4,
                    *__Cr___split_buffer_size_layout_1fc79::<Self, usize>::__get_allocator(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
                    ),
                );
                let _t = rt::guard(t);
                Self::__construct_at_end_move_iterator_usize_ptr_0(
                    t,
                    move_iterator::<*mut usize>::new(__Cr___split_buffer_size_layout_1fc79::<Self, usize>::begin(
                        this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
                    )),
                    move_iterator::<*mut usize>::new(end),
                );
                __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__swap_without_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
                    t as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
                );
            }
        }
        allocator_traits::<allocator<usize>>::__Cr_construct_T_T_T_361_17111::<allocator<usize>, usize>(
            *__Cr___split_buffer_size_layout_1fc79::<Self, usize>::__get_allocator(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
            end,
        );
    }
}

impl __Cr___split_buffer_03b59<basic_string<i8>> {
    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_const_string_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const basic_string<i8>>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_string_a8b6__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_fe78::end(this as *mut __split_buffer_size_layout_fe78),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_6129b(
                *__split_buffer_size_layout_fe78::__get_allocator(this as *mut __split_buffer_size_layout_fe78),
                tx.__pos_,
                __first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*const basic_string<i8>>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_string_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*mut basic_string<i8>>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_string_a8b6__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_fe78::end(this as *mut __split_buffer_size_layout_fe78),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_string::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_19ab0(*__split_buffer_size_layout_fe78::__get_allocator(this as *mut __split_buffer_size_layout_fe78), tx.__pos_, __first.op_deref());
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*mut basic_string<i8>>::__Cr_op_inc_0be8d(&raw mut __first);
        }
    }
}
