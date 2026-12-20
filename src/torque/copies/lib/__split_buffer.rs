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

use crate::lib::__algorithm::move_::__Cr_move__T_T_T_118_f980f;
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_400bf;
use crate::lib::__iterator::move_iterator::move_iterator;
use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocate_at_least::{__Cr___allocate_at_least_T_usize_45_a23df, __allocation_result};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_allocator_string};
use crate::lib::__memory::unique_ptr::{
    unique_ptr_AggregateType, unique_ptr_AstNode, unique_ptr_Binding_LocalLabel, unique_ptr_Binding_LocalValue,
    unique_ptr_BitFieldStructType, unique_ptr_Declarable, unique_ptr_InstanceTypeTree, unique_ptr_Namespace,
    unique_ptr_Rule, unique_ptr_Symbol, unique_ptr_Type,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __Cr___split_buffer_1b0b7, __Cr___split_buffer_size_layout_1fc79,
    __Cr___split_buffer_size_layout_7ae8_f7ae8, __Cr___split_buffer_size_layout_7fc1_07fc1, __split_buffer_3112,
    __split_buffer_9e25__ConstructTransaction, __split_buffer_Block_ptr_ptr_7b24__ConstructTransaction,
    __split_buffer_Declaration_ptr_b1fd__ConstructTransaction, __split_buffer_Field_3beb__ConstructTransaction,
    __split_buffer_Identifier_ptr_2308__ConstructTransaction, __split_buffer_Instruction_d9f4__ConstructTransaction,
    __split_buffer_SourcePosition_145a__ConstructTransaction, __split_buffer_TypeChecker_c211__ConstructTransaction,
    __split_buffer_VisitResult_f7bc__ConstructTransaction, __split_buffer_c685,
    __split_buffer_const_Type_ptr_ef15__ConstructTransaction, __split_buffer_d41d__ConstructTransaction,
    __split_buffer_size_layout_0254, __split_buffer_size_layout_05c1, __split_buffer_size_layout_0e43,
    __split_buffer_size_layout_0fa1, __split_buffer_size_layout_1092, __split_buffer_size_layout_1150,
    __split_buffer_size_layout_1c0f, __split_buffer_size_layout_2232, __split_buffer_size_layout_2ffe,
    __split_buffer_size_layout_3f83, __split_buffer_size_layout_465a, __split_buffer_size_layout_5661,
    __split_buffer_size_layout_56bd, __split_buffer_size_layout_5929, __split_buffer_size_layout_5ad0,
    __split_buffer_size_layout_5f2e, __split_buffer_size_layout_6238, __split_buffer_size_layout_662f,
    __split_buffer_size_layout_6b53, __split_buffer_size_layout_7aaa, __split_buffer_size_layout_84d2,
    __split_buffer_size_layout_93f9, __split_buffer_size_layout_97b6, __split_buffer_size_layout_a00d,
    __split_buffer_size_layout_a633, __split_buffer_size_layout_ac24, __split_buffer_size_layout_b95a,
    __split_buffer_size_layout_b980, __split_buffer_size_layout_c008, __split_buffer_size_layout_c04d,
    __split_buffer_size_layout_cafb, __split_buffer_size_layout_caff, __split_buffer_size_layout_ce14,
    __split_buffer_size_layout_d14c, __split_buffer_size_layout_d7f5, __split_buffer_size_layout_e019,
    __split_buffer_size_layout_f3d5, __split_buffer_size_layout_fe78, __split_buffer_string_a8b6__ConstructTransaction,
    __split_buffer_usize_3b9e,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::{pair_GenericCallable_ptr_string, pair_const_string_JsonValue};
use crate::lib::__vector::vector::{vector_Declaration_ptr, vector_string};
use crate::lib::map::JsonObject;
use crate::lib::string::basic_string;
use crate::src::torque::ast::{
    Annotation, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration, EnumDescription,
    EnumDescription_Entry, Expression, GenericParameter, Identifier, LabelAndTypes, NameAndExpression,
    NameAndTypeExpression, Statement, StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__algorithm::move_::move__string_ptr_string_ptr;
use crate::src::torque::copies::lib::__memory::allocate_at_least::__allocate_at_least_baa3;
use crate::src::torque::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_relocate_0b1b, __uninitialized_allocator_relocate_17a3,
    __uninitialized_allocator_relocate_2335, __uninitialized_allocator_relocate_35aa,
    __uninitialized_allocator_relocate_3d7d, __uninitialized_allocator_relocate_4571,
    __uninitialized_allocator_relocate_48f1, __uninitialized_allocator_relocate_5caa,
    __uninitialized_allocator_relocate_8053, __uninitialized_allocator_relocate_81f1,
    __uninitialized_allocator_relocate_832b, __uninitialized_allocator_relocate_882c,
    __uninitialized_allocator_relocate_a0b9, __uninitialized_allocator_relocate_allocator_BitField_BitField_ptr,
    __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr,
    __uninitialized_allocator_relocate_allocator_Field_Field_ptr, __uninitialized_allocator_relocate_cc8f,
    __uninitialized_allocator_relocate_ce07, __uninitialized_allocator_relocate_e4b7,
    __uninitialized_allocator_relocate_f76b,
};
use crate::src::torque::cpp_builder::Function_Parameter;
use crate::src::torque::declarable::{
    Builtin, Declarable, ExternMacro, GenericCallable, GenericType, Macro, Method, Namespace, RuntimeFunction,
    TypeAlias, TypeConstraint, Value,
};
use crate::src::torque::earley_parser::{Item, MatchedInput, ParseResult, Symbol};
use crate::src::torque::global_context::GlobalContext_KytheInlineMetadata;
use crate::src::torque::implementation_visitor::{Binding, LocalLabel};
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, Field, LabelDeclaration, ObjectSlotKind, Signature, Type,
    TypeChecker, VisitResult,
};
use crate::src::torque::utils::TorqueMessage;

impl __split_buffer_size_layout_2232 {
    /// Relocates the objects in the range `[__first, __first + __n)` to the front of the buffer, then
    /// swaps `__first`, `__n`, and `__capacity` with `__begin_`, `__size_`, and `__capacity_`,
    /// respectively.
    ///
    /// Precondition: `__front_spare() == __n`.
    /// Exceptions: This function has a strong exception guarantee.
    #[inline]
    pub unsafe fn __Cr___relocate_pair_string_JsonValue_ptr_ref_usize_ref_usize_r_2a792(
        this: *mut Self,
        __first: *mut *mut pair_const_string_JsonValue,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_17a3(
            &raw mut (*this).__front_cap_ as *mut allocator<pair_const_string_JsonValue>,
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

impl __split_buffer_size_layout_3f83 {
    #[inline]
    pub unsafe fn __relocate_Annotation_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Annotation,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ce07(
            &raw mut (*this).__front_cap_ as *mut allocator<Annotation>,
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

impl __split_buffer_size_layout_97b6 {
    #[inline]
    pub unsafe fn __relocate_BitField_ptr_ref(
        this: *mut Self,
        __first: *mut *mut BitField,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_BitField_BitField_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<BitField>,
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

impl __split_buffer_size_layout_1150 {
    #[inline]
    pub unsafe fn __relocate_ClassFieldExpression_ptr_ref(
        this: *mut Self,
        __first: *mut *mut ClassFieldExpression,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_5caa(
            &raw mut (*this).__front_cap_ as *mut allocator<ClassFieldExpression>,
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

impl __split_buffer_size_layout_5929 {
    #[inline]
    pub unsafe fn __relocate_ConditionalAnnotation_ptr_ref(
        this: *mut Self,
        __first: *mut *mut ConditionalAnnotation,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_4571(
            &raw mut (*this).__front_cap_ as *mut allocator<ConditionalAnnotation>,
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

impl __split_buffer_size_layout_05c1 {
    #[inline]
    pub unsafe fn __relocate_EnumDescription_ptr_ref(
        this: *mut Self,
        __first: *mut *mut EnumDescription,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_2335(
            &raw mut (*this).__front_cap_ as *mut allocator<EnumDescription>,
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

impl __split_buffer_size_layout_662f {
    #[inline]
    pub unsafe fn __Cr___relocate_Entry_ptr_ref_usize_ref_usize_ref_63b82(
        this: *mut Self,
        __first: *mut *mut EnumDescription_Entry,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<EnumDescription_Entry>,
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

impl __split_buffer_size_layout_56bd {
    #[inline]
    pub unsafe fn __relocate_EnumEntry_ptr_ref(
        this: *mut Self,
        __first: *mut *mut EnumEntry,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_81f1(
            &raw mut (*this).__front_cap_ as *mut allocator<EnumEntry>,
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

impl __split_buffer_size_layout_d14c {
    #[inline]
    pub unsafe fn __relocate_Field_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Field,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Field_Field_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<Field>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }

    /// Relocates the objects in the range `[__first, __pivot)` to the front of the buffer, the
    /// objects in `[__pivot, __first + __n)` to the back of the buffer, then swaps `__first`, `__n`,
    /// and `__capacity` with `__begin_`, `__size_`, and `__capacity_`, respectively.
    ///
    /// Preconditions:
    ///   * `__front_spare() == __pivot - __first`
    ///   * `__back_spare() == __last - __pivot`
    /// Exceptions: This function has a strong exception guarantee if `__first == __pivot` or
    /// `__first + __n == __pivot`.
    #[inline]
    pub unsafe fn __relocate_with_pivot_Field_ptr(
        this: *mut Self,
        __pivot: *mut Field,
        __first: *mut *mut Field,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut Field {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_Field_Field_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<Field>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_Field_Field_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<Field>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_0254 {
    #[inline]
    pub unsafe fn __relocate_KytheInlineMetadata_ptr_ref(
        this: *mut Self,
        __first: *mut *mut GlobalContext_KytheInlineMetadata,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_48f1(
            &raw mut (*this).__front_cap_ as *mut allocator<GlobalContext_KytheInlineMetadata>,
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

impl __split_buffer_size_layout_5ad0 {
    #[inline]
    pub unsafe fn __relocate_Instruction_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Instruction,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_832b(
            &raw mut (*this).__front_cap_ as *mut allocator<Instruction>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot_Instruction_ptr(
        this: *mut Self,
        __pivot: *mut Instruction,
        __first: *mut *mut Instruction,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut Instruction {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_832b(
            &raw mut (*this).__front_cap_ as *mut allocator<Instruction>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_832b(
            &raw mut (*this).__front_cap_ as *mut allocator<Instruction>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_7aaa {
    #[inline]
    pub unsafe fn __relocate_LabelAndTypes_ptr_ref(
        this: *mut Self,
        __first: *mut *mut LabelAndTypes,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_cc8f(
            &raw mut (*this).__front_cap_ as *mut allocator<LabelAndTypes>,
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

impl __split_buffer_size_layout_2ffe {
    #[inline]
    pub unsafe fn __relocate_LabelDeclaration_ptr_ref(
        this: *mut Self,
        __first: *mut *mut LabelDeclaration,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3d7d(
            &raw mut (*this).__front_cap_ as *mut allocator<LabelDeclaration>,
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

impl __Cr___split_buffer_size_layout_7fc1_07fc1 {
    #[inline]
    pub unsafe fn __relocate_ParseResult_ptr_ref(
        this: *mut Self,
        __first: *mut *mut ParseResult,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_0b1b(
            &raw mut (*this).__front_cap_ as *mut allocator<ParseResult>,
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

impl __split_buffer_size_layout_5f2e {
    #[inline]
    pub unsafe fn __relocate_Signature_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Signature,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_e4b7(
            &raw mut (*this).__front_cap_ as *mut allocator<Signature>,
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

impl __split_buffer_size_layout_b980 {
    #[inline]
    pub unsafe fn __relocate_TorqueMessage_ptr_ref(
        this: *mut Self,
        __first: *mut *mut TorqueMessage,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_882c(
            &raw mut (*this).__front_cap_ as *mut allocator<TorqueMessage>,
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

impl __split_buffer_size_layout_6238 {
    #[inline]
    pub unsafe fn __relocate_TypeChecker_ptr_ref(
        this: *mut Self,
        __first: *mut *mut TypeChecker,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_f76b(
            &raw mut (*this).__front_cap_ as *mut allocator<TypeChecker>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot_TypeChecker_ptr(
        this: *mut Self,
        __pivot: *mut TypeChecker,
        __first: *mut *mut TypeChecker,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut TypeChecker {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_f76b(
            &raw mut (*this).__front_cap_ as *mut allocator<TypeChecker>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_f76b(
            &raw mut (*this).__front_cap_ as *mut allocator<TypeChecker>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_a00d {
    #[inline]
    pub unsafe fn __relocate_VisitResult_ptr_ref(
        this: *mut Self,
        __first: *mut *mut VisitResult,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_8053(
            &raw mut (*this).__front_cap_ as *mut allocator<VisitResult>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot_VisitResult_ptr(
        this: *mut Self,
        __pivot: *mut VisitResult,
        __first: *mut *mut VisitResult,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut VisitResult {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_8053(
            &raw mut (*this).__front_cap_ as *mut allocator<VisitResult>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_8053(
            &raw mut (*this).__front_cap_ as *mut allocator<VisitResult>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_ce14 {
    #[inline]
    pub unsafe fn __relocate_Parameter_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Function_Parameter,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_35aa(
            &raw mut (*this).__front_cap_ as *mut allocator<Function_Parameter>,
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

impl __split_buffer_size_layout_f3d5 {
    #[inline]
    pub unsafe fn __Cr___relocate_JsonValue_ptr_ref_usize_ref_usize_ref_744e7(
        this: *mut Self,
        __first: *mut *mut JsonValue,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a0b9(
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
impl rt::Destroy for __Cr___split_buffer_03b59<*const JsonObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const JsonObject>) {
        __Cr___split_buffer_03b59::<*const JsonObject>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const AggregateType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const AggregateType>) {
        __Cr___split_buffer_03b59::<*const AggregateType>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const BuiltinPointerType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const BuiltinPointerType>) {
        __Cr___split_buffer_03b59::<*const BuiltinPointerType>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const ClassType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const ClassType>) {
        __Cr___split_buffer_03b59::<*const ClassType>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const ExternMacro> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const ExternMacro>) {
        __Cr___split_buffer_03b59::<*const ExternMacro>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const Item> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const Item>) {
        __Cr___split_buffer_03b59::<*const Item>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const Type> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const Type>) {
        __Cr___split_buffer_03b59::<*const Type>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_optional_15d95<*const Type>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_optional_15d95<*const Type>>) {
        __Cr___split_buffer_03b59::<__Cr_optional_15d95<*const Type>>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_const_string_JsonValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_const_string_JsonValue>) {
        __Cr___split_buffer_03b59::<pair_const_string_JsonValue>::__Cr_dtor_fee77(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_GenericCallable_ptr_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_GenericCallable_ptr_string>) {
        __Cr___split_buffer_03b59::<pair_GenericCallable_ptr_string>::__Cr_dtor_31375(this)
    }
}

impl rt::Destroy for __split_buffer_c685 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_c685) { __split_buffer_c685::__Cr_dtor_16539(this) }
}

impl rt::Destroy for __split_buffer_3112 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_3112) { __split_buffer_3112::__Cr_dtor_16539(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_InstanceTypeTree> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_InstanceTypeTree>) {
        __Cr___split_buffer_03b59::<unique_ptr_InstanceTypeTree>::__Cr_dtor_5ffca(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_AggregateType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_AggregateType>) {
        __Cr___split_buffer_03b59::<unique_ptr_AggregateType>::__Cr_dtor_0d5da(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_AstNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_AstNode>) {
        __Cr___split_buffer_03b59::<unique_ptr_AstNode>::__Cr_dtor_91cfa(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_Binding_LocalLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_Binding_LocalLabel>) {
        let _hidden = rt::hide_thrown();
        __Cr___split_buffer_03b59::<unique_ptr_Binding_LocalLabel>::__Cr_dtor_4500f(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_Binding_LocalValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_Binding_LocalValue>) {
        let _hidden = rt::hide_thrown();
        __Cr___split_buffer_03b59::<unique_ptr_Binding_LocalValue>::__Cr_dtor_72d4e(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_BitFieldStructType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_BitFieldStructType>) {
        __Cr___split_buffer_03b59::<unique_ptr_BitFieldStructType>::__Cr_dtor_d2130(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_Declarable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_Declarable>) {
        __Cr___split_buffer_03b59::<unique_ptr_Declarable>::__Cr_dtor_98b51(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_Namespace> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_Namespace>) {
        __Cr___split_buffer_03b59::<unique_ptr_Namespace>::__Cr_dtor_d56f8(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_Rule> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_Rule>) {
        __Cr___split_buffer_03b59::<unique_ptr_Rule>::__Cr_dtor_1e097(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_Symbol> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_Symbol>) {
        __Cr___split_buffer_03b59::<unique_ptr_Symbol>::__Cr_dtor_876bb(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_Type> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_Type>) {
        __Cr___split_buffer_03b59::<unique_ptr_Type>::__Cr_dtor_e7a70(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<vector_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<vector_string>) {
        __Cr___split_buffer_03b59::<vector_string>::__Cr_dtor_b5843(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<vector_Declaration_ptr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<vector_Declaration_ptr>) {
        __Cr___split_buffer_03b59::<vector_Declaration_ptr>::__Cr_dtor_754d6(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Annotation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Annotation>) {
        __Cr___split_buffer_03b59::<Annotation>::__Cr_dtor_2d6ee(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Binding<LocalLabel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Binding<LocalLabel>>) {
        __Cr___split_buffer_03b59::<*mut Binding<LocalLabel>>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<BitField> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BitField>) {
        __Cr___split_buffer_03b59::<BitField>::__Cr_dtor_c0f1d(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<BitFieldDeclaration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BitFieldDeclaration>) {
        __Cr___split_buffer_03b59::<BitFieldDeclaration>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut *mut Block> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut *mut Block>) {
        __Cr___split_buffer_1b0b7::<*mut *mut Block>::__Cr_dtor_483f1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Block> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Block>) {
        __Cr___split_buffer_03b59::<*mut Block>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Builtin> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Builtin>) {
        __Cr___split_buffer_03b59::<*mut Builtin>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ClassFieldExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ClassFieldExpression>) {
        __Cr___split_buffer_03b59::<ClassFieldExpression>::__Cr_dtor_516ed(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ConditionalAnnotation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ConditionalAnnotation>) {
        __Cr___split_buffer_03b59::<ConditionalAnnotation>::__Cr_dtor_87e15(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Declarable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Declarable>) {
        __Cr___split_buffer_03b59::<*mut Declarable>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Declaration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Declaration>) {
        __Cr___split_buffer_03b59::<*mut Declaration>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DefinitionLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DefinitionLocation>) {
        __Cr___split_buffer_03b59::<DefinitionLocation>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<EnumDescription> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<EnumDescription>) {
        __Cr___split_buffer_03b59::<EnumDescription>::__Cr_dtor_3db07(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<EnumDescription_Entry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<EnumDescription_Entry>) {
        __Cr___split_buffer_03b59::<EnumDescription_Entry>::__Cr_dtor_b52ab(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<EnumEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<EnumEntry>) {
        __Cr___split_buffer_03b59::<EnumEntry>::__Cr_dtor_7139d(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Expression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Expression>) {
        __Cr___split_buffer_03b59::<*mut Expression>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Field> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Field>) {
        __Cr___split_buffer_03b59::<Field>::__Cr_dtor_39faa(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut GenericCallable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut GenericCallable>) {
        __Cr___split_buffer_03b59::<*mut GenericCallable>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<GenericParameter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<GenericParameter>) {
        __Cr___split_buffer_03b59::<GenericParameter>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut GenericType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut GenericType>) {
        __Cr___split_buffer_03b59::<*mut GenericType>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<GlobalContext_KytheInlineMetadata> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<GlobalContext_KytheInlineMetadata>) {
        __Cr___split_buffer_03b59::<GlobalContext_KytheInlineMetadata>::__Cr_dtor_8a95c(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Identifier> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Identifier>) {
        __Cr___split_buffer_03b59::<*mut Identifier>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Instruction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Instruction>) {
        __Cr___split_buffer_03b59::<Instruction>::__Cr_dtor_a0e41(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Item> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Item>) {
        __Cr___split_buffer_03b59::<Item>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<LabelAndTypes> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<LabelAndTypes>) {
        __Cr___split_buffer_03b59::<LabelAndTypes>::__Cr_dtor_12b83(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<LabelDeclaration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<LabelDeclaration>) {
        __Cr___split_buffer_03b59::<LabelDeclaration>::__Cr_dtor_16878(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Macro> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Macro>) {
        __Cr___split_buffer_03b59::<*mut Macro>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<MatchedInput> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<MatchedInput>) {
        __Cr___split_buffer_03b59::<MatchedInput>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Method> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Method>) {
        __Cr___split_buffer_03b59::<*mut Method>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<NameAndExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<NameAndExpression>) {
        __Cr___split_buffer_03b59::<NameAndExpression>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<NameAndTypeExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<NameAndTypeExpression>) {
        __Cr___split_buffer_03b59::<NameAndTypeExpression>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Namespace> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Namespace>) {
        __Cr___split_buffer_03b59::<*mut Namespace>::__Cr_dtor_16539(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_ObjectSlotKind_dde7 {
    pub base: __Cr___split_buffer_size_layout_1fc79<__split_buffer_ObjectSlotKind_dde7, ObjectSlotKind>,
}

impl rt::Destroy for __split_buffer_ObjectSlotKind_dde7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_ObjectSlotKind_dde7) { __split_buffer_ObjectSlotKind_dde7::dtor(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ParseResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ParseResult>) {
        __Cr___split_buffer_03b59::<ParseResult>::__Cr_dtor_b6991(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut RuntimeFunction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut RuntimeFunction>) {
        __Cr___split_buffer_03b59::<*mut RuntimeFunction>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Signature> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Signature>) {
        __Cr___split_buffer_03b59::<Signature>::__Cr_dtor_08eb3(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<SourceId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<SourceId>) {
        __Cr___split_buffer_03b59::<SourceId>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<SourcePosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<SourcePosition>) {
        __Cr___split_buffer_03b59::<SourcePosition>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Statement> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Statement>) {
        __Cr___split_buffer_03b59::<*mut Statement>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<StructFieldExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<StructFieldExpression>) {
        __Cr___split_buffer_03b59::<StructFieldExpression>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Symbol> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Symbol>) {
        __Cr___split_buffer_03b59::<*mut Symbol>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<TorqueMessage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<TorqueMessage>) {
        __Cr___split_buffer_03b59::<TorqueMessage>::__Cr_dtor_d3c26(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut TryHandler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut TryHandler>) {
        __Cr___split_buffer_03b59::<*mut TryHandler>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut TypeAlias> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut TypeAlias>) {
        __Cr___split_buffer_03b59::<*mut TypeAlias>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<TypeChecker> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<TypeChecker>) {
        __Cr___split_buffer_03b59::<TypeChecker>::__Cr_dtor_661ef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<TypeConstraint> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<TypeConstraint>) {
        __Cr___split_buffer_03b59::<TypeConstraint>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut TypeExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut TypeExpression>) {
        __Cr___split_buffer_03b59::<*mut TypeExpression>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<TypeswitchCase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<TypeswitchCase>) {
        __Cr___split_buffer_03b59::<TypeswitchCase>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Value>) {
        __Cr___split_buffer_03b59::<*mut Value>::__Cr_dtor_16539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<VisitResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<VisitResult>) {
        __Cr___split_buffer_03b59::<VisitResult>::__Cr_dtor_81824(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Function_Parameter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Function_Parameter>) {
        __Cr___split_buffer_03b59::<Function_Parameter>::__Cr_dtor_39a8e(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<JsonValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<JsonValue>) {
        __Cr___split_buffer_03b59::<JsonValue>::__Cr_dtor_d8619(this)
    }
}

impl __Cr___split_buffer_03b59<pair_const_string_JsonValue> {
    #[inline]
    pub unsafe fn __Cr_clear_02175(this: *mut Self) {
        Self::__Cr___destruct_at_end_pair_string_JsonValue_ptr_b071a(
            this,
            __split_buffer_size_layout_2232::begin(this as *mut __split_buffer_size_layout_2232),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_pair_string_JsonValue_ptr_b071a(
        this: *mut Self,
        __new_last: *mut pair_const_string_JsonValue,
    ) {
        Self::__Cr___destruct_at_end_pair_string_JsonValue_ptr_false_type_a6b21(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_pair_string_JsonValue_ptr_false_type_a6b21(
        this: *mut Self,
        __new_last: *mut pair_const_string_JsonValue,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut pair_const_string_JsonValue =
            __split_buffer_size_layout_2232::end(this as *mut __split_buffer_size_layout_2232);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair_const_string_JsonValue>>::__Cr_destroy_T_T_372_29a8d(
                *__split_buffer_size_layout_2232::__get_allocator(this as *mut __split_buffer_size_layout_2232),
                end,
            );
        }
        __split_buffer_size_layout_2232::__set_sentinel(this as *mut __split_buffer_size_layout_2232, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fee77(this: *mut Self) {
        Self::__Cr_clear_02175(this);
        if !__split_buffer_size_layout_2232::__front_cap(this as *mut __split_buffer_size_layout_2232).is_null() {
            allocator_traits::<allocator<pair_const_string_JsonValue>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_2232::__get_allocator(this as *mut __split_buffer_size_layout_2232),
                __split_buffer_size_layout_2232::__front_cap(this as *mut __split_buffer_size_layout_2232),
                __split_buffer_size_layout_2232::capacity(this as *const __split_buffer_size_layout_2232),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<pair_GenericCallable_ptr_string> {
    #[inline]
    pub unsafe fn __Cr_clear_da482(this: *mut Self) {
        Self::__destruct_at_end_pair_GenericCallable_ptr_string_ptr(
            this,
            __split_buffer_size_layout_5661::begin(this as *mut __split_buffer_size_layout_5661),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_GenericCallable_ptr_string_ptr(
        this: *mut Self,
        __new_last: *mut pair_GenericCallable_ptr_string,
    ) {
        Self::__destruct_at_end_pair_GenericCallable_ptr_string_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_GenericCallable_ptr_string_ptr_false_type(
        this: *mut Self,
        __new_last: *mut pair_GenericCallable_ptr_string,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut pair_GenericCallable_ptr_string =
            __split_buffer_size_layout_5661::end(this as *mut __split_buffer_size_layout_5661);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair_GenericCallable_ptr_string>>::__Cr_destroy_T_T_372_477a5::<
                *mut GenericCallable,
            >(
                *__split_buffer_size_layout_5661::__get_allocator(this as *mut __split_buffer_size_layout_5661), end
            );
        }
        __split_buffer_size_layout_5661::__set_sentinel(this as *mut __split_buffer_size_layout_5661, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_31375(this: *mut Self) {
        Self::__Cr_clear_da482(this);
        if !__split_buffer_size_layout_5661::__front_cap(this as *mut __split_buffer_size_layout_5661).is_null() {
            allocator_traits::<allocator<pair_GenericCallable_ptr_string>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_5661::__get_allocator(this as *mut __split_buffer_size_layout_5661),
                __split_buffer_size_layout_5661::__front_cap(this as *mut __split_buffer_size_layout_5661),
                __split_buffer_size_layout_5661::capacity(this as *const __split_buffer_size_layout_5661),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_InstanceTypeTree> {
    #[inline]
    pub unsafe fn __Cr_clear_4e260(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_InstanceTypeTree_ptr(
            this,
            __split_buffer_size_layout_6b53::begin(this as *mut __split_buffer_size_layout_6b53),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_InstanceTypeTree_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_InstanceTypeTree,
    ) {
        Self::__destruct_at_end_unique_ptr_InstanceTypeTree_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_InstanceTypeTree_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_InstanceTypeTree,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut unique_ptr_InstanceTypeTree =
            __split_buffer_size_layout_6b53::end(this as *mut __split_buffer_size_layout_6b53);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_InstanceTypeTree>>::destroy_unique_ptr_InstanceTypeTree_0(
                *__split_buffer_size_layout_6b53::__get_allocator(this as *mut __split_buffer_size_layout_6b53),
                end,
            );
        }
        __split_buffer_size_layout_6b53::__set_sentinel(this as *mut __split_buffer_size_layout_6b53, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5ffca(this: *mut Self) {
        Self::__Cr_clear_4e260(this);
        if !__split_buffer_size_layout_6b53::__front_cap(this as *mut __split_buffer_size_layout_6b53).is_null() {
            allocator_traits::<allocator<unique_ptr_InstanceTypeTree>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_6b53::__get_allocator(this as *mut __split_buffer_size_layout_6b53),
                __split_buffer_size_layout_6b53::__front_cap(this as *mut __split_buffer_size_layout_6b53),
                __split_buffer_size_layout_6b53::capacity(this as *const __split_buffer_size_layout_6b53),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_AggregateType> {
    #[inline]
    pub unsafe fn __Cr_clear_ccfa7(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_AggregateType_ptr(
            this,
            __split_buffer_size_layout_84d2::begin(this as *mut __split_buffer_size_layout_84d2),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_AggregateType_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_AggregateType,
    ) {
        Self::__destruct_at_end_unique_ptr_AggregateType_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_AggregateType_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_AggregateType,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut unique_ptr_AggregateType =
            __split_buffer_size_layout_84d2::end(this as *mut __split_buffer_size_layout_84d2);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_AggregateType>>::destroy_unique_ptr_AggregateType_0(
                *__split_buffer_size_layout_84d2::__get_allocator(this as *mut __split_buffer_size_layout_84d2),
                end,
            );
        }
        __split_buffer_size_layout_84d2::__set_sentinel(this as *mut __split_buffer_size_layout_84d2, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0d5da(this: *mut Self) {
        Self::__Cr_clear_ccfa7(this);
        if !__split_buffer_size_layout_84d2::__front_cap(this as *mut __split_buffer_size_layout_84d2).is_null() {
            allocator_traits::<allocator<unique_ptr_AggregateType>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_84d2::__get_allocator(this as *mut __split_buffer_size_layout_84d2),
                __split_buffer_size_layout_84d2::__front_cap(this as *mut __split_buffer_size_layout_84d2),
                __split_buffer_size_layout_84d2::capacity(this as *const __split_buffer_size_layout_84d2),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_AstNode> {
    #[inline]
    pub unsafe fn __Cr_clear_c136c(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_AstNode_ptr(
            this,
            __split_buffer_size_layout_d7f5::begin(this as *mut __split_buffer_size_layout_d7f5),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_AstNode_ptr(this: *mut Self, __new_last: *mut unique_ptr_AstNode) {
        Self::__destruct_at_end_unique_ptr_AstNode_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_AstNode_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_AstNode,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut unique_ptr_AstNode =
            __split_buffer_size_layout_d7f5::end(this as *mut __split_buffer_size_layout_d7f5);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_AstNode>>::destroy_unique_ptr_AstNode_0(
                *__split_buffer_size_layout_d7f5::__get_allocator(this as *mut __split_buffer_size_layout_d7f5),
                end,
            );
        }
        __split_buffer_size_layout_d7f5::__set_sentinel(this as *mut __split_buffer_size_layout_d7f5, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_91cfa(this: *mut Self) {
        Self::__Cr_clear_c136c(this);
        if !__split_buffer_size_layout_d7f5::__front_cap(this as *mut __split_buffer_size_layout_d7f5).is_null() {
            allocator_traits::<allocator<unique_ptr_AstNode>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_d7f5::__get_allocator(this as *mut __split_buffer_size_layout_d7f5),
                __split_buffer_size_layout_d7f5::__front_cap(this as *mut __split_buffer_size_layout_d7f5),
                __split_buffer_size_layout_d7f5::capacity(this as *const __split_buffer_size_layout_d7f5),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_Binding_LocalLabel> {
    #[inline]
    pub unsafe fn __Cr_clear_12ae4(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Binding_LocalLabel_ptr(
            this,
            __split_buffer_size_layout_0fa1::begin(this as *mut __split_buffer_size_layout_0fa1),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Binding_LocalLabel_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_Binding_LocalLabel,
    ) {
        Self::__destruct_at_end_unique_ptr_Binding_LocalLabel_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Binding_LocalLabel_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Binding_LocalLabel,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut unique_ptr_Binding_LocalLabel =
            __split_buffer_size_layout_0fa1::end(this as *mut __split_buffer_size_layout_0fa1);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_Binding_LocalLabel>>::destroy_unique_ptr_Binding_LocalLabel_0(
                *__split_buffer_size_layout_0fa1::__get_allocator(this as *mut __split_buffer_size_layout_0fa1),
                end,
            );
        }
        __split_buffer_size_layout_0fa1::__set_sentinel(this as *mut __split_buffer_size_layout_0fa1, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4500f(this: *mut Self) {
        Self::__Cr_clear_12ae4(this);
        if !__split_buffer_size_layout_0fa1::__front_cap(this as *mut __split_buffer_size_layout_0fa1).is_null() {
            allocator_traits::<allocator<unique_ptr_Binding_LocalLabel>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_0fa1::__get_allocator(this as *mut __split_buffer_size_layout_0fa1),
                __split_buffer_size_layout_0fa1::__front_cap(this as *mut __split_buffer_size_layout_0fa1),
                __split_buffer_size_layout_0fa1::capacity(this as *const __split_buffer_size_layout_0fa1),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_Binding_LocalValue> {
    #[inline]
    pub unsafe fn __Cr_clear_57418(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Binding_LocalValue_ptr(
            this,
            __split_buffer_size_layout_e019::begin(this as *mut __split_buffer_size_layout_e019),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Binding_LocalValue_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_Binding_LocalValue,
    ) {
        Self::__destruct_at_end_unique_ptr_Binding_LocalValue_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Binding_LocalValue_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Binding_LocalValue,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut unique_ptr_Binding_LocalValue =
            __split_buffer_size_layout_e019::end(this as *mut __split_buffer_size_layout_e019);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_Binding_LocalValue>>::destroy_unique_ptr_Binding_LocalValue_0(
                *__split_buffer_size_layout_e019::__get_allocator(this as *mut __split_buffer_size_layout_e019),
                end,
            );
        }
        __split_buffer_size_layout_e019::__set_sentinel(this as *mut __split_buffer_size_layout_e019, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_72d4e(this: *mut Self) {
        Self::__Cr_clear_57418(this);
        if !__split_buffer_size_layout_e019::__front_cap(this as *mut __split_buffer_size_layout_e019).is_null() {
            allocator_traits::<allocator<unique_ptr_Binding_LocalValue>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_e019::__get_allocator(this as *mut __split_buffer_size_layout_e019),
                __split_buffer_size_layout_e019::__front_cap(this as *mut __split_buffer_size_layout_e019),
                __split_buffer_size_layout_e019::capacity(this as *const __split_buffer_size_layout_e019),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_BitFieldStructType> {
    #[inline]
    pub unsafe fn __Cr_clear_dfe8a(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_BitFieldStructType_ptr(
            this,
            __split_buffer_size_layout_a633::begin(this as *mut __split_buffer_size_layout_a633),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_BitFieldStructType_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_BitFieldStructType,
    ) {
        Self::__destruct_at_end_unique_ptr_BitFieldStructType_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_BitFieldStructType_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_BitFieldStructType,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut unique_ptr_BitFieldStructType =
            __split_buffer_size_layout_a633::end(this as *mut __split_buffer_size_layout_a633);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_BitFieldStructType>>::destroy_unique_ptr_BitFieldStructType_0(
                *__split_buffer_size_layout_a633::__get_allocator(this as *mut __split_buffer_size_layout_a633),
                end,
            );
        }
        __split_buffer_size_layout_a633::__set_sentinel(this as *mut __split_buffer_size_layout_a633, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d2130(this: *mut Self) {
        Self::__Cr_clear_dfe8a(this);
        if !__split_buffer_size_layout_a633::__front_cap(this as *mut __split_buffer_size_layout_a633).is_null() {
            allocator_traits::<allocator<unique_ptr_BitFieldStructType>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_a633::__get_allocator(this as *mut __split_buffer_size_layout_a633),
                __split_buffer_size_layout_a633::__front_cap(this as *mut __split_buffer_size_layout_a633),
                __split_buffer_size_layout_a633::capacity(this as *const __split_buffer_size_layout_a633),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_Declarable> {
    #[inline]
    pub unsafe fn __Cr_clear_aeb21(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Declarable_ptr(
            this,
            __split_buffer_size_layout_c04d::begin(this as *mut __split_buffer_size_layout_c04d),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Declarable_ptr(this: *mut Self, __new_last: *mut unique_ptr_Declarable) {
        Self::__destruct_at_end_unique_ptr_Declarable_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Declarable_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Declarable,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut unique_ptr_Declarable =
            __split_buffer_size_layout_c04d::end(this as *mut __split_buffer_size_layout_c04d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_Declarable>>::destroy_unique_ptr_Declarable_0(
                *__split_buffer_size_layout_c04d::__get_allocator(this as *mut __split_buffer_size_layout_c04d),
                end,
            );
        }
        __split_buffer_size_layout_c04d::__set_sentinel(this as *mut __split_buffer_size_layout_c04d, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_98b51(this: *mut Self) {
        Self::__Cr_clear_aeb21(this);
        if !__split_buffer_size_layout_c04d::__front_cap(this as *mut __split_buffer_size_layout_c04d).is_null() {
            allocator_traits::<allocator<unique_ptr_Declarable>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_c04d::__get_allocator(this as *mut __split_buffer_size_layout_c04d),
                __split_buffer_size_layout_c04d::__front_cap(this as *mut __split_buffer_size_layout_c04d),
                __split_buffer_size_layout_c04d::capacity(this as *const __split_buffer_size_layout_c04d),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_Namespace> {
    #[inline]
    pub unsafe fn __Cr_clear_c1a63(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Namespace_ptr(
            this,
            __split_buffer_size_layout_c008::begin(this as *mut __split_buffer_size_layout_c008),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Namespace_ptr(this: *mut Self, __new_last: *mut unique_ptr_Namespace) {
        Self::__destruct_at_end_unique_ptr_Namespace_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Namespace_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Namespace,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut unique_ptr_Namespace =
            __split_buffer_size_layout_c008::end(this as *mut __split_buffer_size_layout_c008);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_Namespace>>::destroy_unique_ptr_Namespace_0(
                *__split_buffer_size_layout_c008::__get_allocator(this as *mut __split_buffer_size_layout_c008),
                end,
            );
        }
        __split_buffer_size_layout_c008::__set_sentinel(this as *mut __split_buffer_size_layout_c008, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d56f8(this: *mut Self) {
        Self::__Cr_clear_c1a63(this);
        if !__split_buffer_size_layout_c008::__front_cap(this as *mut __split_buffer_size_layout_c008).is_null() {
            allocator_traits::<allocator<unique_ptr_Namespace>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_c008::__get_allocator(this as *mut __split_buffer_size_layout_c008),
                __split_buffer_size_layout_c008::__front_cap(this as *mut __split_buffer_size_layout_c008),
                __split_buffer_size_layout_c008::capacity(this as *const __split_buffer_size_layout_c008),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_Rule> {
    #[inline]
    pub unsafe fn __Cr_clear_174cf(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Rule_ptr(
            this,
            __split_buffer_size_layout_ac24::begin(this as *mut __split_buffer_size_layout_ac24),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Rule_ptr(this: *mut Self, __new_last: *mut unique_ptr_Rule) {
        Self::__destruct_at_end_unique_ptr_Rule_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Rule_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Rule,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut unique_ptr_Rule =
            __split_buffer_size_layout_ac24::end(this as *mut __split_buffer_size_layout_ac24);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_Rule>>::destroy_unique_ptr_Rule_0(
                *__split_buffer_size_layout_ac24::__get_allocator(this as *mut __split_buffer_size_layout_ac24),
                end,
            );
        }
        __split_buffer_size_layout_ac24::__set_sentinel(this as *mut __split_buffer_size_layout_ac24, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1e097(this: *mut Self) {
        Self::__Cr_clear_174cf(this);
        if !__split_buffer_size_layout_ac24::__front_cap(this as *mut __split_buffer_size_layout_ac24).is_null() {
            allocator_traits::<allocator<unique_ptr_Rule>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_ac24::__get_allocator(this as *mut __split_buffer_size_layout_ac24),
                __split_buffer_size_layout_ac24::__front_cap(this as *mut __split_buffer_size_layout_ac24),
                __split_buffer_size_layout_ac24::capacity(this as *const __split_buffer_size_layout_ac24),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_Symbol> {
    #[inline]
    pub unsafe fn __Cr_clear_b2e85(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Symbol_ptr(
            this,
            __split_buffer_size_layout_0e43::begin(this as *mut __split_buffer_size_layout_0e43),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Symbol_ptr(this: *mut Self, __new_last: *mut unique_ptr_Symbol) {
        Self::__destruct_at_end_unique_ptr_Symbol_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Symbol_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Symbol,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut unique_ptr_Symbol =
            __split_buffer_size_layout_0e43::end(this as *mut __split_buffer_size_layout_0e43);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_Symbol>>::destroy_unique_ptr_Symbol_0(
                *__split_buffer_size_layout_0e43::__get_allocator(this as *mut __split_buffer_size_layout_0e43),
                end,
            );
        }
        __split_buffer_size_layout_0e43::__set_sentinel(this as *mut __split_buffer_size_layout_0e43, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_876bb(this: *mut Self) {
        Self::__Cr_clear_b2e85(this);
        if !__split_buffer_size_layout_0e43::__front_cap(this as *mut __split_buffer_size_layout_0e43).is_null() {
            allocator_traits::<allocator<unique_ptr_Symbol>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_0e43::__get_allocator(this as *mut __split_buffer_size_layout_0e43),
                __split_buffer_size_layout_0e43::__front_cap(this as *mut __split_buffer_size_layout_0e43),
                __split_buffer_size_layout_0e43::capacity(this as *const __split_buffer_size_layout_0e43),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_Type> {
    #[inline]
    pub unsafe fn __Cr_clear_c2425(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_Type_ptr(
            this,
            __split_buffer_size_layout_cafb::begin(this as *mut __split_buffer_size_layout_cafb),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Type_ptr(this: *mut Self, __new_last: *mut unique_ptr_Type) {
        Self::__destruct_at_end_unique_ptr_Type_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_Type_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Type,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut unique_ptr_Type =
            __split_buffer_size_layout_cafb::end(this as *mut __split_buffer_size_layout_cafb);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_Type>>::destroy_unique_ptr_Type_0(
                *__split_buffer_size_layout_cafb::__get_allocator(this as *mut __split_buffer_size_layout_cafb),
                end,
            );
        }
        __split_buffer_size_layout_cafb::__set_sentinel(this as *mut __split_buffer_size_layout_cafb, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e7a70(this: *mut Self) {
        Self::__Cr_clear_c2425(this);
        if !__split_buffer_size_layout_cafb::__front_cap(this as *mut __split_buffer_size_layout_cafb).is_null() {
            allocator_traits::<allocator<unique_ptr_Type>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_cafb::__get_allocator(this as *mut __split_buffer_size_layout_cafb),
                __split_buffer_size_layout_cafb::__front_cap(this as *mut __split_buffer_size_layout_cafb),
                __split_buffer_size_layout_cafb::capacity(this as *const __split_buffer_size_layout_cafb),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<vector_string> {
    #[inline]
    pub unsafe fn __Cr_clear_13596(this: *mut Self) {
        Self::__destruct_at_end_vector_string_ptr(
            this,
            __split_buffer_size_layout_b95a::begin(this as *mut __split_buffer_size_layout_b95a),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_vector_string_ptr(this: *mut Self, __new_last: *mut vector_string) {
        Self::__destruct_at_end_vector_string_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_vector_string_ptr_false_type(
        this: *mut Self,
        __new_last: *mut vector_string,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut vector_string =
            __split_buffer_size_layout_b95a::end(this as *mut __split_buffer_size_layout_b95a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<vector_string>>::destroy_vector_string_0(
                *__split_buffer_size_layout_b95a::__get_allocator(this as *mut __split_buffer_size_layout_b95a),
                end,
            );
        }
        __split_buffer_size_layout_b95a::__set_sentinel(this as *mut __split_buffer_size_layout_b95a, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b5843(this: *mut Self) {
        Self::__Cr_clear_13596(this);
        if !__split_buffer_size_layout_b95a::__front_cap(this as *mut __split_buffer_size_layout_b95a).is_null() {
            allocator_traits::<allocator<vector_string>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_b95a::__get_allocator(this as *mut __split_buffer_size_layout_b95a),
                __split_buffer_size_layout_b95a::__front_cap(this as *mut __split_buffer_size_layout_b95a),
                __split_buffer_size_layout_b95a::capacity(this as *const __split_buffer_size_layout_b95a),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<vector_Declaration_ptr> {
    #[inline]
    pub unsafe fn __Cr_clear_1ccb4(this: *mut Self) {
        Self::__destruct_at_end_vector_Declaration_ptr_ptr(
            this,
            __split_buffer_size_layout_93f9::begin(this as *mut __split_buffer_size_layout_93f9),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_vector_Declaration_ptr_ptr(
        this: *mut Self,
        __new_last: *mut vector_Declaration_ptr,
    ) {
        Self::__destruct_at_end_vector_Declaration_ptr_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_vector_Declaration_ptr_ptr_false_type(
        this: *mut Self,
        __new_last: *mut vector_Declaration_ptr,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut vector_Declaration_ptr =
            __split_buffer_size_layout_93f9::end(this as *mut __split_buffer_size_layout_93f9);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<vector_Declaration_ptr>>::destroy_vector_Declaration_ptr_0(
                *__split_buffer_size_layout_93f9::__get_allocator(this as *mut __split_buffer_size_layout_93f9),
                end,
            );
        }
        __split_buffer_size_layout_93f9::__set_sentinel(this as *mut __split_buffer_size_layout_93f9, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_754d6(this: *mut Self) {
        Self::__Cr_clear_1ccb4(this);
        if !__split_buffer_size_layout_93f9::__front_cap(this as *mut __split_buffer_size_layout_93f9).is_null() {
            allocator_traits::<allocator<vector_Declaration_ptr>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_93f9::__get_allocator(this as *mut __split_buffer_size_layout_93f9),
                __split_buffer_size_layout_93f9::__front_cap(this as *mut __split_buffer_size_layout_93f9),
                __split_buffer_size_layout_93f9::capacity(this as *const __split_buffer_size_layout_93f9),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<Annotation> {
    #[inline]
    pub unsafe fn __Cr_clear_03873(this: *mut Self) {
        Self::__destruct_at_end_Annotation_ptr(
            this,
            __split_buffer_size_layout_3f83::begin(this as *mut __split_buffer_size_layout_3f83),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Annotation_ptr(this: *mut Self, __new_last: *mut Annotation) {
        Self::__destruct_at_end_Annotation_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Annotation_ptr_false_type(
        this: *mut Self,
        __new_last: *mut Annotation,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut Annotation =
            __split_buffer_size_layout_3f83::end(this as *mut __split_buffer_size_layout_3f83);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Annotation>>::destroy_Annotation_0(
                *__split_buffer_size_layout_3f83::__get_allocator(this as *mut __split_buffer_size_layout_3f83),
                end,
            );
        }
        __split_buffer_size_layout_3f83::__set_sentinel(this as *mut __split_buffer_size_layout_3f83, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2d6ee(this: *mut Self) {
        Self::__Cr_clear_03873(this);
        if !__split_buffer_size_layout_3f83::__front_cap(this as *mut __split_buffer_size_layout_3f83).is_null() {
            allocator_traits::<allocator<Annotation>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_3f83::__get_allocator(this as *mut __split_buffer_size_layout_3f83),
                __split_buffer_size_layout_3f83::__front_cap(this as *mut __split_buffer_size_layout_3f83),
                __split_buffer_size_layout_3f83::capacity(this as *const __split_buffer_size_layout_3f83),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<BitField> {
    #[inline]
    pub unsafe fn __Cr_clear_06436(this: *mut Self) {
        Self::__destruct_at_end_BitField_ptr(
            this,
            __split_buffer_size_layout_97b6::begin(this as *mut __split_buffer_size_layout_97b6),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BitField_ptr(this: *mut Self, __new_last: *mut BitField) {
        Self::__destruct_at_end_BitField_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BitField_ptr_false_type(
        this: *mut Self,
        __new_last: *mut BitField,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut BitField = __split_buffer_size_layout_97b6::end(this as *mut __split_buffer_size_layout_97b6);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<BitField>>::destroy_BitField_0(
                *__split_buffer_size_layout_97b6::__get_allocator(this as *mut __split_buffer_size_layout_97b6),
                end,
            );
        }
        __split_buffer_size_layout_97b6::__set_sentinel(this as *mut __split_buffer_size_layout_97b6, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c0f1d(this: *mut Self) {
        Self::__Cr_clear_06436(this);
        if !__split_buffer_size_layout_97b6::__front_cap(this as *mut __split_buffer_size_layout_97b6).is_null() {
            allocator_traits::<allocator<BitField>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_97b6::__get_allocator(this as *mut __split_buffer_size_layout_97b6),
                __split_buffer_size_layout_97b6::__front_cap(this as *mut __split_buffer_size_layout_97b6),
                __split_buffer_size_layout_97b6::capacity(this as *const __split_buffer_size_layout_97b6),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<ClassFieldExpression> {
    #[inline]
    pub unsafe fn __Cr_clear_75972(this: *mut Self) {
        Self::__destruct_at_end_ClassFieldExpression_ptr(
            this,
            __split_buffer_size_layout_1150::begin(this as *mut __split_buffer_size_layout_1150),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ClassFieldExpression_ptr(this: *mut Self, __new_last: *mut ClassFieldExpression) {
        Self::__destruct_at_end_ClassFieldExpression_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ClassFieldExpression_ptr_false_type(
        this: *mut Self,
        __new_last: *mut ClassFieldExpression,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut ClassFieldExpression =
            __split_buffer_size_layout_1150::end(this as *mut __split_buffer_size_layout_1150);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<ClassFieldExpression>>::destroy_ClassFieldExpression_0(
                *__split_buffer_size_layout_1150::__get_allocator(this as *mut __split_buffer_size_layout_1150),
                end,
            );
        }
        __split_buffer_size_layout_1150::__set_sentinel(this as *mut __split_buffer_size_layout_1150, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_516ed(this: *mut Self) {
        Self::__Cr_clear_75972(this);
        if !__split_buffer_size_layout_1150::__front_cap(this as *mut __split_buffer_size_layout_1150).is_null() {
            allocator_traits::<allocator<ClassFieldExpression>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_1150::__get_allocator(this as *mut __split_buffer_size_layout_1150),
                __split_buffer_size_layout_1150::__front_cap(this as *mut __split_buffer_size_layout_1150),
                __split_buffer_size_layout_1150::capacity(this as *const __split_buffer_size_layout_1150),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<ConditionalAnnotation> {
    #[inline]
    pub unsafe fn __Cr_clear_60367(this: *mut Self) {
        Self::__destruct_at_end_ConditionalAnnotation_ptr(
            this,
            __split_buffer_size_layout_5929::begin(this as *mut __split_buffer_size_layout_5929),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ConditionalAnnotation_ptr(this: *mut Self, __new_last: *mut ConditionalAnnotation) {
        Self::__destruct_at_end_ConditionalAnnotation_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ConditionalAnnotation_ptr_false_type(
        this: *mut Self,
        __new_last: *mut ConditionalAnnotation,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut ConditionalAnnotation =
            __split_buffer_size_layout_5929::end(this as *mut __split_buffer_size_layout_5929);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<ConditionalAnnotation>>::destroy_ConditionalAnnotation_0(
                *__split_buffer_size_layout_5929::__get_allocator(this as *mut __split_buffer_size_layout_5929),
                end,
            );
        }
        __split_buffer_size_layout_5929::__set_sentinel(this as *mut __split_buffer_size_layout_5929, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_87e15(this: *mut Self) {
        Self::__Cr_clear_60367(this);
        if !__split_buffer_size_layout_5929::__front_cap(this as *mut __split_buffer_size_layout_5929).is_null() {
            allocator_traits::<allocator<ConditionalAnnotation>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_5929::__get_allocator(this as *mut __split_buffer_size_layout_5929),
                __split_buffer_size_layout_5929::__front_cap(this as *mut __split_buffer_size_layout_5929),
                __split_buffer_size_layout_5929::capacity(this as *const __split_buffer_size_layout_5929),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<EnumDescription> {
    #[inline]
    pub unsafe fn __Cr_clear_3b0da(this: *mut Self) {
        Self::__destruct_at_end_EnumDescription_ptr(
            this,
            __split_buffer_size_layout_05c1::begin(this as *mut __split_buffer_size_layout_05c1),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_EnumDescription_ptr(this: *mut Self, __new_last: *mut EnumDescription) {
        Self::__destruct_at_end_EnumDescription_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_EnumDescription_ptr_false_type(
        this: *mut Self,
        __new_last: *mut EnumDescription,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut EnumDescription =
            __split_buffer_size_layout_05c1::end(this as *mut __split_buffer_size_layout_05c1);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<EnumDescription>>::destroy_EnumDescription_0(
                *__split_buffer_size_layout_05c1::__get_allocator(this as *mut __split_buffer_size_layout_05c1),
                end,
            );
        }
        __split_buffer_size_layout_05c1::__set_sentinel(this as *mut __split_buffer_size_layout_05c1, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3db07(this: *mut Self) {
        Self::__Cr_clear_3b0da(this);
        if !__split_buffer_size_layout_05c1::__front_cap(this as *mut __split_buffer_size_layout_05c1).is_null() {
            allocator_traits::<allocator<EnumDescription>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_05c1::__get_allocator(this as *mut __split_buffer_size_layout_05c1),
                __split_buffer_size_layout_05c1::__front_cap(this as *mut __split_buffer_size_layout_05c1),
                __split_buffer_size_layout_05c1::capacity(this as *const __split_buffer_size_layout_05c1),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<EnumDescription_Entry> {
    #[inline]
    pub unsafe fn __Cr_clear_009d9(this: *mut Self) {
        Self::__Cr___destruct_at_end_Entry_ptr_c3e28(
            this,
            __split_buffer_size_layout_662f::begin(this as *mut __split_buffer_size_layout_662f),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_Entry_ptr_c3e28(this: *mut Self, __new_last: *mut EnumDescription_Entry) {
        Self::__Cr___destruct_at_end_Entry_ptr_false_type_863ee(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_Entry_ptr_false_type_863ee(
        this: *mut Self,
        __new_last: *mut EnumDescription_Entry,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut EnumDescription_Entry =
            __split_buffer_size_layout_662f::end(this as *mut __split_buffer_size_layout_662f);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<EnumDescription_Entry>>::__Cr_destroy_Entry_0_allocator_Entry_ref_Entry_ptr_372_13c71(*__split_buffer_size_layout_662f::__get_allocator(this as *mut __split_buffer_size_layout_662f), end);
        }
        __split_buffer_size_layout_662f::__set_sentinel(this as *mut __split_buffer_size_layout_662f, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b52ab(this: *mut Self) {
        Self::__Cr_clear_009d9(this);
        if !__split_buffer_size_layout_662f::__front_cap(this as *mut __split_buffer_size_layout_662f).is_null() {
            allocator_traits::<allocator<EnumDescription_Entry>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_662f::__get_allocator(this as *mut __split_buffer_size_layout_662f),
                __split_buffer_size_layout_662f::__front_cap(this as *mut __split_buffer_size_layout_662f),
                __split_buffer_size_layout_662f::capacity(this as *const __split_buffer_size_layout_662f),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<EnumEntry> {
    #[inline]
    pub unsafe fn __Cr_clear_6d422(this: *mut Self) {
        Self::__destruct_at_end_EnumEntry_ptr(
            this,
            __split_buffer_size_layout_56bd::begin(this as *mut __split_buffer_size_layout_56bd),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_EnumEntry_ptr(this: *mut Self, __new_last: *mut EnumEntry) {
        Self::__destruct_at_end_EnumEntry_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_EnumEntry_ptr_false_type(
        this: *mut Self,
        __new_last: *mut EnumEntry,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut EnumEntry =
            __split_buffer_size_layout_56bd::end(this as *mut __split_buffer_size_layout_56bd);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<EnumEntry>>::destroy_EnumEntry_0(
                *__split_buffer_size_layout_56bd::__get_allocator(this as *mut __split_buffer_size_layout_56bd),
                end,
            );
        }
        __split_buffer_size_layout_56bd::__set_sentinel(this as *mut __split_buffer_size_layout_56bd, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7139d(this: *mut Self) {
        Self::__Cr_clear_6d422(this);
        if !__split_buffer_size_layout_56bd::__front_cap(this as *mut __split_buffer_size_layout_56bd).is_null() {
            allocator_traits::<allocator<EnumEntry>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_56bd::__get_allocator(this as *mut __split_buffer_size_layout_56bd),
                __split_buffer_size_layout_56bd::__front_cap(this as *mut __split_buffer_size_layout_56bd),
                __split_buffer_size_layout_56bd::capacity(this as *const __split_buffer_size_layout_56bd),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<Field> {
    #[inline]
    pub unsafe fn __Cr_clear_3d600(this: *mut Self) {
        Self::__destruct_at_end_Field_ptr(
            this,
            __split_buffer_size_layout_d14c::begin(this as *mut __split_buffer_size_layout_d14c),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Field_ptr(this: *mut Self, __new_last: *mut Field) {
        Self::__destruct_at_end_Field_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_const_Field_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const Field>,
        __n: usize,
    ) {
        let mut tx: __split_buffer_Field_3beb__ConstructTransaction =
            __split_buffer_Field_3beb__ConstructTransaction::new(
                this,
                __split_buffer_size_layout_d14c::end(this as *mut __split_buffer_size_layout_d14c),
                __n,
            );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<Field>>::construct_Field_Field_ref_0(
                *__split_buffer_size_layout_d14c::__get_allocator(this as *mut __split_buffer_size_layout_d14c),
                tx.__pos_,
                __first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*const Field>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Field_ptr_false_type(
        this: *mut Self,
        __new_last: *mut Field,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut Field = __split_buffer_size_layout_d14c::end(this as *mut __split_buffer_size_layout_d14c);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Field>>::destroy_Field_0(
                *__split_buffer_size_layout_d14c::__get_allocator(this as *mut __split_buffer_size_layout_d14c),
                end,
            );
        }
        __split_buffer_size_layout_d14c::__set_sentinel(this as *mut __split_buffer_size_layout_d14c, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_39faa(this: *mut Self) {
        Self::__Cr_clear_3d600(this);
        if !__split_buffer_size_layout_d14c::__front_cap(this as *mut __split_buffer_size_layout_d14c).is_null() {
            allocator_traits::<allocator<Field>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_d14c::__get_allocator(this as *mut __split_buffer_size_layout_d14c),
                __split_buffer_size_layout_d14c::__front_cap(this as *mut __split_buffer_size_layout_d14c),
                __split_buffer_size_layout_d14c::capacity(this as *const __split_buffer_size_layout_d14c),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<GlobalContext_KytheInlineMetadata> {
    #[inline]
    pub unsafe fn __Cr_clear_f3375(this: *mut Self) {
        Self::__destruct_at_end_KytheInlineMetadata_ptr(
            this,
            __split_buffer_size_layout_0254::begin(this as *mut __split_buffer_size_layout_0254),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_KytheInlineMetadata_ptr(
        this: *mut Self,
        __new_last: *mut GlobalContext_KytheInlineMetadata,
    ) {
        Self::__destruct_at_end_KytheInlineMetadata_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_KytheInlineMetadata_ptr_false_type(
        this: *mut Self,
        __new_last: *mut GlobalContext_KytheInlineMetadata,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut GlobalContext_KytheInlineMetadata =
            __split_buffer_size_layout_0254::end(this as *mut __split_buffer_size_layout_0254);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<GlobalContext_KytheInlineMetadata>>::destroy_KytheInlineMetadata_0(
                *__split_buffer_size_layout_0254::__get_allocator(this as *mut __split_buffer_size_layout_0254),
                end,
            );
        }
        __split_buffer_size_layout_0254::__set_sentinel(this as *mut __split_buffer_size_layout_0254, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8a95c(this: *mut Self) {
        Self::__Cr_clear_f3375(this);
        if !__split_buffer_size_layout_0254::__front_cap(this as *mut __split_buffer_size_layout_0254).is_null() {
            allocator_traits::<allocator<GlobalContext_KytheInlineMetadata>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_0254::__get_allocator(this as *mut __split_buffer_size_layout_0254),
                __split_buffer_size_layout_0254::__front_cap(this as *mut __split_buffer_size_layout_0254),
                __split_buffer_size_layout_0254::capacity(this as *const __split_buffer_size_layout_0254),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<Instruction> {
    #[inline]
    pub unsafe fn __Cr_clear_ca10d(this: *mut Self) {
        Self::__destruct_at_end_Instruction_ptr(
            this,
            __split_buffer_size_layout_5ad0::begin(this as *mut __split_buffer_size_layout_5ad0),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Instruction_ptr(this: *mut Self, __new_last: *mut Instruction) {
        Self::__destruct_at_end_Instruction_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_Instruction_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*mut Instruction>,
        __n: usize,
    ) {
        let mut tx: __split_buffer_Instruction_d9f4__ConstructTransaction =
            __split_buffer_Instruction_d9f4__ConstructTransaction::new(
                this,
                __split_buffer_size_layout_5ad0::end(this as *mut __split_buffer_size_layout_5ad0),
                __n,
            );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<Instruction>>::construct_allocator_Instruction_ref(
                *__split_buffer_size_layout_5ad0::__get_allocator(this as *mut __split_buffer_size_layout_5ad0),
                tx.__pos_,
                __first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*mut Instruction>::__Cr_op_inc_0be8d(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Instruction_ptr_false_type(
        this: *mut Self,
        __new_last: *mut Instruction,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut Instruction =
            __split_buffer_size_layout_5ad0::end(this as *mut __split_buffer_size_layout_5ad0);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Instruction>>::destroy_Instruction_0(
                *__split_buffer_size_layout_5ad0::__get_allocator(this as *mut __split_buffer_size_layout_5ad0),
                end,
            );
        }
        __split_buffer_size_layout_5ad0::__set_sentinel(this as *mut __split_buffer_size_layout_5ad0, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a0e41(this: *mut Self) {
        Self::__Cr_clear_ca10d(this);
        if !__split_buffer_size_layout_5ad0::__front_cap(this as *mut __split_buffer_size_layout_5ad0).is_null() {
            allocator_traits::<allocator<Instruction>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_5ad0::__get_allocator(this as *mut __split_buffer_size_layout_5ad0),
                __split_buffer_size_layout_5ad0::__front_cap(this as *mut __split_buffer_size_layout_5ad0),
                __split_buffer_size_layout_5ad0::capacity(this as *const __split_buffer_size_layout_5ad0),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<LabelAndTypes> {
    #[inline]
    pub unsafe fn __Cr_clear_e7907(this: *mut Self) {
        Self::__destruct_at_end_LabelAndTypes_ptr(
            this,
            __split_buffer_size_layout_7aaa::begin(this as *mut __split_buffer_size_layout_7aaa),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_LabelAndTypes_ptr(this: *mut Self, __new_last: *mut LabelAndTypes) {
        Self::__destruct_at_end_LabelAndTypes_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_LabelAndTypes_ptr_false_type(
        this: *mut Self,
        __new_last: *mut LabelAndTypes,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut LabelAndTypes =
            __split_buffer_size_layout_7aaa::end(this as *mut __split_buffer_size_layout_7aaa);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<LabelAndTypes>>::destroy_LabelAndTypes_0(
                *__split_buffer_size_layout_7aaa::__get_allocator(this as *mut __split_buffer_size_layout_7aaa),
                end,
            );
        }
        __split_buffer_size_layout_7aaa::__set_sentinel(this as *mut __split_buffer_size_layout_7aaa, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_12b83(this: *mut Self) {
        Self::__Cr_clear_e7907(this);
        if !__split_buffer_size_layout_7aaa::__front_cap(this as *mut __split_buffer_size_layout_7aaa).is_null() {
            allocator_traits::<allocator<LabelAndTypes>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_7aaa::__get_allocator(this as *mut __split_buffer_size_layout_7aaa),
                __split_buffer_size_layout_7aaa::__front_cap(this as *mut __split_buffer_size_layout_7aaa),
                __split_buffer_size_layout_7aaa::capacity(this as *const __split_buffer_size_layout_7aaa),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<LabelDeclaration> {
    #[inline]
    pub unsafe fn __Cr_clear_4a7f2(this: *mut Self) {
        Self::__destruct_at_end_LabelDeclaration_ptr(
            this,
            __split_buffer_size_layout_2ffe::begin(this as *mut __split_buffer_size_layout_2ffe),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_LabelDeclaration_ptr(this: *mut Self, __new_last: *mut LabelDeclaration) {
        Self::__destruct_at_end_LabelDeclaration_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_LabelDeclaration_ptr_false_type(
        this: *mut Self,
        __new_last: *mut LabelDeclaration,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut LabelDeclaration =
            __split_buffer_size_layout_2ffe::end(this as *mut __split_buffer_size_layout_2ffe);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<LabelDeclaration>>::destroy_LabelDeclaration_0(
                *__split_buffer_size_layout_2ffe::__get_allocator(this as *mut __split_buffer_size_layout_2ffe),
                end,
            );
        }
        __split_buffer_size_layout_2ffe::__set_sentinel(this as *mut __split_buffer_size_layout_2ffe, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_16878(this: *mut Self) {
        Self::__Cr_clear_4a7f2(this);
        if !__split_buffer_size_layout_2ffe::__front_cap(this as *mut __split_buffer_size_layout_2ffe).is_null() {
            allocator_traits::<allocator<LabelDeclaration>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_2ffe::__get_allocator(this as *mut __split_buffer_size_layout_2ffe),
                __split_buffer_size_layout_2ffe::__front_cap(this as *mut __split_buffer_size_layout_2ffe),
                __split_buffer_size_layout_2ffe::capacity(this as *const __split_buffer_size_layout_2ffe),
            );
        }
    }
}

impl __split_buffer_ObjectSlotKind_dde7 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __Cr___split_buffer_size_layout_1fc79::<Self, ObjectSlotKind>::begin(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ObjectSlotKind>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut ObjectSlotKind) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut ObjectSlotKind,
        p2: integral_constant<bool>,
    ) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        __Cr___split_buffer_size_layout_1fc79::<Self, ObjectSlotKind>::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ObjectSlotKind>,
            end,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator<u8>) {
        *(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ObjectSlotKind>) =
            __Cr___split_buffer_size_layout_1fc79::<Self, ObjectSlotKind>::new(__a);
        if __cap > 0 {
            let allocation: __allocation_result<*mut u8> = __allocate_at_least_baa3(
                __Cr___split_buffer_size_layout_1fc79::<Self, ObjectSlotKind>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ObjectSlotKind>,
                ),
                __cap,
            );
            __Cr___split_buffer_size_layout_1fc79::<Self, ObjectSlotKind>::__set_data(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ObjectSlotKind>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut ObjectSlotKind = __Cr___split_buffer_size_layout_1fc79::<Self, ObjectSlotKind>::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ObjectSlotKind>,
        )
        .add(__start);
        __Cr___split_buffer_size_layout_1fc79::<Self, ObjectSlotKind>::__set_valid_range(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ObjectSlotKind>,
            begin,
            begin,
        );
        __Cr___split_buffer_size_layout_1fc79::<Self, ObjectSlotKind>::__set_capacity(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ObjectSlotKind>,
            __cap,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__Cr___split_buffer_size_layout_1fc79::<Self, ObjectSlotKind>::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ObjectSlotKind>,
        )
        .is_null()
        {
            allocator_traits::<allocator<u8>>::__Cr_deallocate_T_T_usize_80f13(
                __Cr___split_buffer_size_layout_1fc79::<Self, ObjectSlotKind>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ObjectSlotKind>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<Self, ObjectSlotKind>::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, ObjectSlotKind>,
                ),
                __Cr___split_buffer_size_layout_1fc79::<Self, ObjectSlotKind>::capacity(
                    this as *const __Cr___split_buffer_size_layout_1fc79<Self, ObjectSlotKind>,
                ),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<ParseResult> {
    #[inline]
    pub unsafe fn __Cr_clear_ccdfa(this: *mut Self) {
        Self::__destruct_at_end_ParseResult_ptr(
            this,
            __Cr___split_buffer_size_layout_7fc1_07fc1::begin(this as *mut __Cr___split_buffer_size_layout_7fc1_07fc1),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ParseResult_ptr(this: *mut Self, __new_last: *mut ParseResult) {
        Self::__destruct_at_end_ParseResult_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ParseResult_ptr_false_type(
        this: *mut Self,
        __new_last: *mut ParseResult,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut ParseResult =
            __Cr___split_buffer_size_layout_7fc1_07fc1::end(this as *mut __Cr___split_buffer_size_layout_7fc1_07fc1);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<ParseResult>>::destroy_ParseResult_0(
                *__Cr___split_buffer_size_layout_7fc1_07fc1::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_7fc1_07fc1,
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_7fc1_07fc1::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_7fc1_07fc1,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b6991(this: *mut Self) {
        Self::__Cr_clear_ccdfa(this);
        if !__Cr___split_buffer_size_layout_7fc1_07fc1::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_7fc1_07fc1,
        )
        .is_null()
        {
            allocator_traits::<allocator<ParseResult>>::__Cr_deallocate_T_T_usize_80f13(
                __Cr___split_buffer_size_layout_7fc1_07fc1::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_7fc1_07fc1,
                ),
                __Cr___split_buffer_size_layout_7fc1_07fc1::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_7fc1_07fc1,
                ),
                __Cr___split_buffer_size_layout_7fc1_07fc1::capacity(
                    this as *const __Cr___split_buffer_size_layout_7fc1_07fc1,
                ),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<Signature> {
    #[inline]
    pub unsafe fn __Cr_clear_b9dcd(this: *mut Self) {
        Self::__destruct_at_end_Signature_ptr(
            this,
            __split_buffer_size_layout_5f2e::begin(this as *mut __split_buffer_size_layout_5f2e),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Signature_ptr(this: *mut Self, __new_last: *mut Signature) {
        Self::__destruct_at_end_Signature_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Signature_ptr_false_type(
        this: *mut Self,
        __new_last: *mut Signature,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut Signature =
            __split_buffer_size_layout_5f2e::end(this as *mut __split_buffer_size_layout_5f2e);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Signature>>::destroy_Signature_0(
                *__split_buffer_size_layout_5f2e::__get_allocator(this as *mut __split_buffer_size_layout_5f2e),
                end,
            );
        }
        __split_buffer_size_layout_5f2e::__set_sentinel(this as *mut __split_buffer_size_layout_5f2e, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_08eb3(this: *mut Self) {
        Self::__Cr_clear_b9dcd(this);
        if !__split_buffer_size_layout_5f2e::__front_cap(this as *mut __split_buffer_size_layout_5f2e).is_null() {
            allocator_traits::<allocator<Signature>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_5f2e::__get_allocator(this as *mut __split_buffer_size_layout_5f2e),
                __split_buffer_size_layout_5f2e::__front_cap(this as *mut __split_buffer_size_layout_5f2e),
                __split_buffer_size_layout_5f2e::capacity(this as *const __split_buffer_size_layout_5f2e),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<TorqueMessage> {
    #[inline]
    pub unsafe fn __Cr_clear_af319(this: *mut Self) {
        Self::__destruct_at_end_TorqueMessage_ptr(
            this,
            __split_buffer_size_layout_b980::begin(this as *mut __split_buffer_size_layout_b980),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_TorqueMessage_ptr(this: *mut Self, __new_last: *mut TorqueMessage) {
        Self::__destruct_at_end_TorqueMessage_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_TorqueMessage_ptr_false_type(
        this: *mut Self,
        __new_last: *mut TorqueMessage,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut TorqueMessage =
            __split_buffer_size_layout_b980::end(this as *mut __split_buffer_size_layout_b980);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TorqueMessage>>::destroy_allocator_TorqueMessage_ref(
                *__split_buffer_size_layout_b980::__get_allocator(this as *mut __split_buffer_size_layout_b980),
                end,
            );
        }
        __split_buffer_size_layout_b980::__set_sentinel(this as *mut __split_buffer_size_layout_b980, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d3c26(this: *mut Self) {
        Self::__Cr_clear_af319(this);
        if !__split_buffer_size_layout_b980::__front_cap(this as *mut __split_buffer_size_layout_b980).is_null() {
            allocator_traits::<allocator<TorqueMessage>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_b980::__get_allocator(this as *mut __split_buffer_size_layout_b980),
                __split_buffer_size_layout_b980::__front_cap(this as *mut __split_buffer_size_layout_b980),
                __split_buffer_size_layout_b980::capacity(this as *const __split_buffer_size_layout_b980),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<TypeChecker> {
    #[inline]
    pub unsafe fn __Cr_clear_1e136(this: *mut Self) {
        Self::__destruct_at_end_TypeChecker_ptr(
            this,
            __split_buffer_size_layout_6238::begin(this as *mut __split_buffer_size_layout_6238),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_TypeChecker_ptr(this: *mut Self, __new_last: *mut TypeChecker) {
        Self::__destruct_at_end_TypeChecker_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_TypeChecker_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*mut TypeChecker>,
        __n: usize,
    ) {
        let mut tx: __split_buffer_TypeChecker_c211__ConstructTransaction =
            __split_buffer_TypeChecker_c211__ConstructTransaction::new(
                this,
                __split_buffer_size_layout_6238::end(this as *mut __split_buffer_size_layout_6238),
                __n,
            );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<TypeChecker>>::__Cr_construct_TypeChecker_TypeChecker_ref_0_allocator_TypeChecker_ref_TypeChecker_ptr_TypeC_e0b3b(*__split_buffer_size_layout_6238::__get_allocator(this as *mut __split_buffer_size_layout_6238), tx.__pos_, __first.op_deref());
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*mut TypeChecker>::__Cr_op_inc_0be8d(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_TypeChecker_ptr_false_type(
        this: *mut Self,
        __new_last: *mut TypeChecker,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut TypeChecker =
            __split_buffer_size_layout_6238::end(this as *mut __split_buffer_size_layout_6238);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TypeChecker>>::destroy_TypeChecker_0(
                *__split_buffer_size_layout_6238::__get_allocator(this as *mut __split_buffer_size_layout_6238),
                end,
            );
        }
        __split_buffer_size_layout_6238::__set_sentinel(this as *mut __split_buffer_size_layout_6238, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_661ef(this: *mut Self) {
        Self::__Cr_clear_1e136(this);
        if !__split_buffer_size_layout_6238::__front_cap(this as *mut __split_buffer_size_layout_6238).is_null() {
            allocator_traits::<allocator<TypeChecker>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_6238::__get_allocator(this as *mut __split_buffer_size_layout_6238),
                __split_buffer_size_layout_6238::__front_cap(this as *mut __split_buffer_size_layout_6238),
                __split_buffer_size_layout_6238::capacity(this as *const __split_buffer_size_layout_6238),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<VisitResult> {
    #[inline]
    pub unsafe fn __Cr_clear_b35ca(this: *mut Self) {
        Self::__destruct_at_end_VisitResult_ptr(
            this,
            __split_buffer_size_layout_a00d::begin(this as *mut __split_buffer_size_layout_a00d),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_VisitResult_ptr(this: *mut Self, __new_last: *mut VisitResult) {
        Self::__destruct_at_end_VisitResult_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_VisitResult_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*mut VisitResult>,
        __n: usize,
    ) {
        let mut tx: __split_buffer_VisitResult_f7bc__ConstructTransaction =
            __split_buffer_VisitResult_f7bc__ConstructTransaction::new(
                this,
                __split_buffer_size_layout_a00d::end(this as *mut __split_buffer_size_layout_a00d),
                __n,
            );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<VisitResult>>::__Cr_construct_VisitResult_VisitResult_ref_0_allocator_VisitResult_ref_VisitResult_ptr_Visit_0fe2a(*__split_buffer_size_layout_a00d::__get_allocator(this as *mut __split_buffer_size_layout_a00d), tx.__pos_, __first.op_deref());
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*mut VisitResult>::__Cr_op_inc_0be8d(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_VisitResult_ptr_false_type(
        this: *mut Self,
        __new_last: *mut VisitResult,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut VisitResult =
            __split_buffer_size_layout_a00d::end(this as *mut __split_buffer_size_layout_a00d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<VisitResult>>::destroy_VisitResult_0(
                *__split_buffer_size_layout_a00d::__get_allocator(this as *mut __split_buffer_size_layout_a00d),
                end,
            );
        }
        __split_buffer_size_layout_a00d::__set_sentinel(this as *mut __split_buffer_size_layout_a00d, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_81824(this: *mut Self) {
        Self::__Cr_clear_b35ca(this);
        if !__split_buffer_size_layout_a00d::__front_cap(this as *mut __split_buffer_size_layout_a00d).is_null() {
            allocator_traits::<allocator<VisitResult>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_a00d::__get_allocator(this as *mut __split_buffer_size_layout_a00d),
                __split_buffer_size_layout_a00d::__front_cap(this as *mut __split_buffer_size_layout_a00d),
                __split_buffer_size_layout_a00d::capacity(this as *const __split_buffer_size_layout_a00d),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<Function_Parameter> {
    #[inline]
    pub unsafe fn __Cr_clear_52a14(this: *mut Self) {
        Self::__destruct_at_end_Parameter_ptr(
            this,
            __split_buffer_size_layout_ce14::begin(this as *mut __split_buffer_size_layout_ce14),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Parameter_ptr(this: *mut Self, __new_last: *mut Function_Parameter) {
        Self::__destruct_at_end_Parameter_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Parameter_ptr_false_type(
        this: *mut Self,
        __new_last: *mut Function_Parameter,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut Function_Parameter =
            __split_buffer_size_layout_ce14::end(this as *mut __split_buffer_size_layout_ce14);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Function_Parameter>>::destroy_Parameter_0(
                *__split_buffer_size_layout_ce14::__get_allocator(this as *mut __split_buffer_size_layout_ce14),
                end,
            );
        }
        __split_buffer_size_layout_ce14::__set_sentinel(this as *mut __split_buffer_size_layout_ce14, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_39a8e(this: *mut Self) {
        Self::__Cr_clear_52a14(this);
        if !__split_buffer_size_layout_ce14::__front_cap(this as *mut __split_buffer_size_layout_ce14).is_null() {
            allocator_traits::<allocator<Function_Parameter>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_ce14::__get_allocator(this as *mut __split_buffer_size_layout_ce14),
                __split_buffer_size_layout_ce14::__front_cap(this as *mut __split_buffer_size_layout_ce14),
                __split_buffer_size_layout_ce14::capacity(this as *const __split_buffer_size_layout_ce14),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<JsonValue> {
    #[inline]
    pub unsafe fn __Cr_clear_c8413(this: *mut Self) {
        Self::__Cr___destruct_at_end_JsonValue_ptr_7efcb(
            this,
            __split_buffer_size_layout_f3d5::begin(this as *mut __split_buffer_size_layout_f3d5),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_JsonValue_ptr_7efcb(this: *mut Self, __new_last: *mut JsonValue) {
        Self::__Cr___destruct_at_end_JsonValue_ptr_false_type_4a223(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_JsonValue_ptr_false_type_4a223(
        this: *mut Self,
        __new_last: *mut JsonValue,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut JsonValue =
            __split_buffer_size_layout_f3d5::end(this as *mut __split_buffer_size_layout_f3d5);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<JsonValue>>::__Cr_destroy_JsonValue_0_allocator_JsonValue_ref_JsonValue_ptr_372_24eee(*__split_buffer_size_layout_f3d5::__get_allocator(this as *mut __split_buffer_size_layout_f3d5), end);
        }
        __split_buffer_size_layout_f3d5::__set_sentinel(this as *mut __split_buffer_size_layout_f3d5, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d8619(this: *mut Self) {
        Self::__Cr_clear_c8413(this);
        if !__split_buffer_size_layout_f3d5::__front_cap(this as *mut __split_buffer_size_layout_f3d5).is_null() {
            allocator_traits::<allocator<JsonValue>>::__Cr_deallocate_T_T_usize_80f13(
                __split_buffer_size_layout_f3d5::__get_allocator(this as *mut __split_buffer_size_layout_f3d5),
                __split_buffer_size_layout_f3d5::__front_cap(this as *mut __split_buffer_size_layout_f3d5),
                __split_buffer_size_layout_f3d5::capacity(this as *const __split_buffer_size_layout_f3d5),
            );
        }
    }
}

impl rt::Destroy for __split_buffer_d41d__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_d41d__ConstructTransaction) {
        __split_buffer_d41d__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_const_Type_ptr_ef15__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_const_Type_ptr_ef15__ConstructTransaction) {
        __split_buffer_const_Type_ptr_ef15__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_Block_ptr_ptr_7b24__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Block_ptr_ptr_7b24__ConstructTransaction) {
        __split_buffer_Block_ptr_ptr_7b24__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_Declaration_ptr_b1fd__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Declaration_ptr_b1fd__ConstructTransaction) {
        __split_buffer_Declaration_ptr_b1fd__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_9e25__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_9e25__ConstructTransaction) {
        __split_buffer_9e25__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_Field_3beb__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Field_3beb__ConstructTransaction) {
        __split_buffer_Field_3beb__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_Identifier_ptr_2308__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Identifier_ptr_2308__ConstructTransaction) {
        __split_buffer_Identifier_ptr_2308__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_Instruction_d9f4__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Instruction_d9f4__ConstructTransaction) {
        __split_buffer_Instruction_d9f4__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_SourcePosition_145a__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SourcePosition_145a__ConstructTransaction) {
        __split_buffer_SourcePosition_145a__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_TypeChecker_c211__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_TypeChecker_c211__ConstructTransaction) {
        __split_buffer_TypeChecker_c211__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_VisitResult_f7bc__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_VisitResult_f7bc__ConstructTransaction) {
        __split_buffer_VisitResult_f7bc__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl __Cr___split_buffer_03b59<*const Type> {
    ///  Default constructs __n objects starting at `end()`
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_62bab(this: *mut Self, __n: usize) {
        let mut tx: __split_buffer_const_Type_ptr_ef15__ConstructTransaction =
            __split_buffer_const_Type_ptr_ef15__ConstructTransaction::new(
                this,
                __split_buffer_size_layout_1c0f::end(this as *mut __split_buffer_size_layout_1c0f),
                __n,
            );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<*const Type>>::construct_const_Type_ptr_0(
                *__split_buffer_size_layout_1c0f::__get_allocator(this as *mut __split_buffer_size_layout_1c0f),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<basic_string<i8>> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_fe586(this: *mut Self, __n: usize) {
        let mut tx: __split_buffer_string_a8b6__ConstructTransaction =
            __split_buffer_string_a8b6__ConstructTransaction::new(
                this,
                __split_buffer_size_layout_fe78::end(this as *mut __split_buffer_size_layout_fe78),
                __n,
            );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_string::__Cr_construct_string_0_allocator_string_ref_string_ptr_361_6e5af(
                *__split_buffer_size_layout_fe78::__get_allocator(this as *mut __split_buffer_size_layout_fe78),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_move_iterator_string_ptr_0_move_iterator_string_ptr_move_iterator_string_p_93214(
        this: *mut Self,
        __first: move_iterator<*mut basic_string<i8>>,
        __last: move_iterator<*mut basic_string<i8>>,
    ) {
        Self::__Cr___construct_at_end_with_size_move_iterator_string_ptr_move_iterator_string_ptr_usize_796_6cc82(
            this,
            __first,
            __Cr_distance_T_T_73_400bf::<basic_string<i8>>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_move_iterator_string_ptr_move_iterator_string_ptr_usize_796_6cc82(
        this: *mut Self,
        mut __first: move_iterator<*mut basic_string<i8>>,
        __n: usize,
    ) {
        let mut tx: __split_buffer_string_a8b6__ConstructTransaction =
            __split_buffer_string_a8b6__ConstructTransaction::new(
                this,
                __split_buffer_size_layout_fe78::end(this as *mut __split_buffer_size_layout_fe78),
                __n,
            );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_3e583(
                *__split_buffer_size_layout_fe78::__get_allocator(this as *mut __split_buffer_size_layout_fe78),
                tx.__pos_,
                move_iterator::<*mut basic_string<i8>>::__Cr_op_deref_const_990fd(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<*mut basic_string<i8>>::__Cr_op_inc_4a153(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_3341(
        this: *mut Self,
        mut __first: reverse_iterator___wrap_iter_string_ptr,
        __n: usize,
    ) {
        let mut tx: __split_buffer_string_a8b6__ConstructTransaction =
            __split_buffer_string_a8b6__ConstructTransaction::new(
                this,
                __split_buffer_size_layout_fe78::end(this as *mut __split_buffer_size_layout_fe78),
                __n,
            );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_string::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_8bd7b(*__split_buffer_size_layout_fe78::__get_allocator(this as *mut __split_buffer_size_layout_fe78), tx.__pos_, __first.__Cr_op_deref_const_390b9());
            tx.__pos_ = tx.__pos_.add(1);
            reverse_iterator___wrap_iter_string_ptr::__Cr_op_inc_993af(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_string_string_ref_943_15ce6(this: *mut Self, __args: *mut basic_string<i8>) {
        let mut end: *mut basic_string<i8> =
            __split_buffer_size_layout_fe78::end(this as *mut __split_buffer_size_layout_fe78);
        if __split_buffer_size_layout_fe78::__back_spare(this as *const __split_buffer_size_layout_fe78) == 0 {
            if __split_buffer_size_layout_fe78::__front_spare(this as *const __split_buffer_size_layout_fe78) > 0 {
                let mut d =
                    __split_buffer_size_layout_fe78::__front_spare(this as *const __split_buffer_size_layout_fe78)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__string_ptr_string_ptr(
                    __split_buffer_size_layout_fe78::begin(this as *mut __split_buffer_size_layout_fe78),
                    end,
                    __split_buffer_size_layout_fe78::begin(this as *mut __split_buffer_size_layout_fe78)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_fe78::__set_valid_range(
                    this as *mut __split_buffer_size_layout_fe78,
                    __split_buffer_size_layout_fe78::begin(this as *mut __split_buffer_size_layout_fe78)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_fe78::capacity(
                        this as *const __split_buffer_size_layout_fe78,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_95699(
                    t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_fe78::__get_allocator(this as *mut __split_buffer_size_layout_fe78),
                );
                let _t = rt::guard(t);
                Self::__Cr___construct_at_end_move_iterator_string_ptr_0_move_iterator_string_ptr_move_iterator_string_p_93214(t, move_iterator::<*mut basic_string<i8>>::new(__split_buffer_size_layout_fe78::begin(this as *mut __split_buffer_size_layout_fe78)), move_iterator::<*mut basic_string<i8>>::new(end));
                __split_buffer_size_layout_fe78::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_fe78,
                    t as *mut __split_buffer_size_layout_fe78,
                );
            }
        }
        allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_3e583(
            *__split_buffer_size_layout_fe78::__get_allocator(this as *mut __split_buffer_size_layout_fe78),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_fe78::__set_sentinel(this as *mut __split_buffer_size_layout_fe78, end);
    }
}

impl __Cr___split_buffer_03b59<DefinitionLocation> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_05a02(this: *mut Self, __n: usize) {
        let mut tx: __split_buffer_9e25__ConstructTransaction = __split_buffer_9e25__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_1092::end(this as *mut __split_buffer_size_layout_1092),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<DefinitionLocation>>::construct_DefinitionLocation_0(
                *__split_buffer_size_layout_1092::__get_allocator(this as *mut __split_buffer_size_layout_1092),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<SourcePosition> {
    ///  Copy constructs __n objects starting at `end()` from __x
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == old size() + __n
    ///  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[inline]
    pub unsafe fn __construct_at_end_SourcePosition_ref(this: *mut Self, __n: usize, __x: *const SourcePosition) {
        let mut tx: __split_buffer_SourcePosition_145a__ConstructTransaction =
            __split_buffer_SourcePosition_145a__ConstructTransaction::new(
                this,
                __Cr___split_buffer_size_layout_7ae8_f7ae8::end(
                    this as *mut __Cr___split_buffer_size_layout_7ae8_f7ae8,
                ),
                __n,
            );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<SourcePosition>>::__Cr_construct_T_T_T_361_f5341(
                *__Cr___split_buffer_size_layout_7ae8_f7ae8::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_7ae8_f7ae8,
                ),
                tx.__pos_,
                __x,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<*mut Declaration> {
    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_Declaration_ptr_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*mut *mut Declaration>,
        __n: usize,
    ) {
        let mut tx: __split_buffer_Declaration_ptr_b1fd__ConstructTransaction =
            __split_buffer_Declaration_ptr_b1fd__ConstructTransaction::new(
                this,
                __split_buffer_size_layout_caff::end(this as *mut __split_buffer_size_layout_caff),
                __n,
            );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<*mut Declaration>>::__Cr_construct_T_T_T_361_39e6f::<*mut Declaration>(
                *__split_buffer_size_layout_caff::__get_allocator(this as *mut __split_buffer_size_layout_caff),
                tx.__pos_,
                *__first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*mut *mut Declaration>::__Cr_op_inc_0be8d(&raw mut __first);
        }
    }
}

impl __split_buffer_usize_3b9e {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_usize_allocator_usize_ref_bbd46(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator<usize>,
    ) {
        *(this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>) =
            __Cr___split_buffer_size_layout_1fc79::<Self, usize>::new(__a);
        if __cap > 0 {
            let allocation: __allocation_result<*mut usize> = __Cr___allocate_at_least_T_usize_45_a23df::<usize>(
                __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
                ),
                __cap,
            );
            __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__set_data(
                this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut usize = __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
        )
        .add(__start);
        __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__set_valid_range(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
            begin,
            begin,
        );
        __Cr___split_buffer_size_layout_1fc79::<Self, usize>::__set_capacity(
            this as *mut __Cr___split_buffer_size_layout_1fc79<Self, usize>,
            __cap,
        );
    }
}

impl __Cr___split_buffer_03b59<*const JsonObject> {
    #[inline]
    pub unsafe fn emplace_back_JsonObject_ptr_ref(this: *mut Self, __args: *const *const JsonObject) {
        let mut end: *mut *const JsonObject =
            __split_buffer_size_layout_465a::end(this as *mut __split_buffer_size_layout_465a);
        if __split_buffer_size_layout_465a::__back_spare(this as *const __split_buffer_size_layout_465a) == 0 {
            if __split_buffer_size_layout_465a::__front_spare(this as *const __split_buffer_size_layout_465a) > 0 {
                let mut d =
                    __split_buffer_size_layout_465a::__front_spare(this as *const __split_buffer_size_layout_465a)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = __Cr_move__T_T_T_118_f980f::<*const JsonObject>(
                    __split_buffer_size_layout_465a::begin(this as *mut __split_buffer_size_layout_465a),
                    end,
                    __split_buffer_size_layout_465a::begin(this as *mut __split_buffer_size_layout_465a)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_465a::__set_valid_range(
                    this as *mut __split_buffer_size_layout_465a,
                    __split_buffer_size_layout_465a::begin(this as *mut __split_buffer_size_layout_465a)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_465a::capacity(
                        this as *const __split_buffer_size_layout_465a,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_95699(
                    t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_465a::__get_allocator(this as *mut __split_buffer_size_layout_465a),
                );
                let _t = rt::guard(t);
                Self::__Cr___construct_at_end_T_T_789_3c8f1(
                    t,
                    move_iterator::<*mut *const JsonObject>::new(__split_buffer_size_layout_465a::begin(
                        this as *mut __split_buffer_size_layout_465a,
                    )),
                    move_iterator::<*mut *const JsonObject>::new(end),
                );
                __split_buffer_size_layout_465a::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_465a,
                    t as *mut __split_buffer_size_layout_465a,
                );
            }
        }
        allocator_traits::<allocator<*const JsonObject>>::__Cr_construct_T_T_T_361_39e6f::<*const JsonObject>(
            *__split_buffer_size_layout_465a::__get_allocator(this as *mut __split_buffer_size_layout_465a),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_465a::__set_sentinel(this as *mut __split_buffer_size_layout_465a, end);
    }
}
