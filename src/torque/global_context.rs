// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/global-context.cc, src/torque/global-context.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_internal::{PlatformSmiTagging, kSmiShiftSize, kSmiTagSize};
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, unique_ptr_Declarable};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair};
use crate::lib::__vector::vector::{
    vector_KytheInlineMetadata, vector_pair_TorqueMacro_ptr_SourceId, vector_unique_ptr_Declarable,
};
use crate::lib::map::{map_SourceId_PerFileStreams, map_string_usize};
use crate::lib::set::{set_CppInclude, set_SourceId, set_pair_TorqueMacro_ptr_SourceId};
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_cmp_i8_char_traits_i8_allocator_i8_string_ref,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::src::base::contextual::{ContextualVariable, ContextualVariable_Scope};
use crate::src::common::globals::{
    kCppHeapPointerSlotSize, kExternalPointerSlotSize, kSystemPointerSize, kTaggedSize, kTrustedPointerSize,
};
use crate::src::torque::ast::{Ast, IncludeSelector, include_selector};
use crate::src::torque::copies::lib::__memory::unique_ptr::make_unique_Namespace_i8_ptr_ref_0;
use crate::src::torque::cpp_builder::File;
use crate::src::torque::declarable::{CurrentScope, Namespace, Scope, TorqueMacro};
use crate::src::torque::source_positions::{
    CurrentSourceFile, CurrentSourcePosition, LineAndColumn, SourceId, SourcePosition,
};
use crate::src::torque::utils::kBaseNamespaceName;
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::offset_of;

impl GlobalContext {
    pub unsafe fn ctor(this: *mut Self, ast: *mut Ast) {
        (*this).collect_language_server_data_ = false;
        (*this).collect_kythe_data_ = false;
        (*this).force_assert_statements_ = false;
        (*this).annotate_ir_ = false;
        (*this).output_rust_ = false;
        (*this).torque_dwarf_ = false;
        (*this).has_kythe_inline_metadata_ = false;
        <basic_string<i8>>::ctor_0(
            &raw mut (*this).kythe_default_corpus_,
            rt::EMPTY.as_ptr(),
            rt::zeroed!(allocator<i8>),
        );

        Ast::ctor_Ast_ref(&raw mut (*this).ast_, ast);

        (*this).declarables_ = vector_unique_ptr_Declarable::new();

        set_CppInclude::ctor(&raw mut (*this).cpp_includes_);

        map_SourceId_PerFileStreams::ctor(&raw mut (*this).generated_per_file_);

        map_string_usize::ctor(&raw mut (*this).fresh_ids_);

        (*this).macros_for_cc_debug_output_ = vector_pair_TorqueMacro_ptr_SourceId::new();

        set_pair_TorqueMacro_ptr_SourceId::ctor(&raw mut (*this).macros_for_cc_debug_output_set_);

        (*this).instance_types_initialized_ = false;
        rt::local!(current_scope, ContextualVariable_Scope<CurrentScope, *mut Scope>);
        ContextualVariable_Scope::<CurrentScope, *mut Scope>::base_ctor_mutrtcvoid_mutrtcvoid_ref_39_baeb6(
            current_scope,
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        let _current_scope = rt::guard(current_scope);
        rt::local!(current_source_position, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
        ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
            current_source_position,
            &mut SourcePosition {
                source: *ContextualVariable::<CurrentSourceFile, SourceId>::base_Get_33263(),
                start: LineAndColumn::Invalid(),
                end: LineAndColumn::Invalid(),
            },
        );
        let _current_source_position = rt::guard(current_source_position);
        (*this).default_namespace_ =
            Self::RegisterDeclarable::<Namespace>(this, make_unique_Namespace_i8_ptr_ref_0(*kBaseNamespaceName.p()));
    }
}

impl TargetArchitecture {
    pub unsafe fn ctor(this: *mut Self, force_32bit: bool) {
        (*this).tagged_size_ = if force_32bit { size_of::<i32>() } else { kTaggedSize as usize };
        (*this).raw_ptr_size_ = if force_32bit { size_of::<i32>() } else { kSystemPointerSize as usize };
        (*this).smi_tag_and_shift_size_ =
            kSmiTagSize + if force_32bit { PlatformSmiTagging::kSmiShiftSize as i32 } else { kSmiShiftSize };
        (*this).external_ptr_size_ = if force_32bit { size_of::<i32>() } else { kExternalPointerSlotSize as usize };
        (*this).cppheap_ptr_size_ = if force_32bit { size_of::<i32>() } else { kCppHeapPointerSlotSize as usize };
        (*this).trusted_ptr_size_ = if force_32bit { size_of::<i32>() } else { kTrustedPointerSize as usize };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppInclude {
    pub include_path: basic_string<i8>,
    pub include_selector: IncludeSelector,
}

impl rt::Destroy for CppInclude {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppInclude) { CppInclude::dtor(this) }
}

impl CppInclude {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).include_path, &raw mut (*p1).include_path);
        (*this).include_selector = (*p1).include_selector;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).include_path); }

    #[inline]
    pub unsafe fn csa_selected(this: *const Self) -> bool {
        (*this).include_selector == include_selector::kCSA || (*this).include_selector == include_selector::kAny
    }
}

#[inline]
pub unsafe fn op_lt(lhs: *const CppInclude, rhs: *const CppInclude) -> bool {
    if op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const (*lhs).include_path, &raw const (*rhs).include_path) {
        return (*lhs).include_selector < (*rhs).include_selector;
    }
    __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6(
        op_cmp_i8_char_traits_i8_allocator_i8_string_ref(
            &raw const (*lhs).include_path,
            &raw const (*rhs).include_path,
        ),
        _CmpUnspecifiedParam { _empty: 0 },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalContext {
    pub collect_language_server_data_: bool,
    pub collect_kythe_data_: bool,
    pub force_assert_statements_: bool,
    pub annotate_ir_: bool,
    pub output_rust_: bool,
    pub torque_dwarf_: bool,
    pub has_kythe_inline_metadata_: bool,
    pub kythe_default_corpus_: basic_string<i8>,
    pub default_namespace_: *mut Namespace,
    pub ast_: Ast,
    pub declarables_: vector_unique_ptr_Declarable,
    pub cpp_includes_: set_CppInclude,
    pub generated_per_file_: map_SourceId_PerFileStreams,
    pub fresh_ids_: map_string_usize,
    pub macros_for_cc_debug_output_: vector_pair_TorqueMacro_ptr_SourceId,
    pub macros_for_cc_debug_output_set_: set_pair_TorqueMacro_ptr_SourceId,
    pub instance_types_initialized_: bool,
}

impl rt::Destroy for GlobalContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalContext) { GlobalContext::dtor(this) }
}

impl GlobalContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        set_pair_TorqueMacro_ptr_SourceId::__Cr_dtor_335df(&raw mut (*this).macros_for_cc_debug_output_set_);
        vector_pair_TorqueMacro_ptr_SourceId::__Cr_dtor_29b11(&raw mut (*this).macros_for_cc_debug_output_);
        map_string_usize::__Cr_dtor_80209(&raw mut (*this).fresh_ids_);
        map_SourceId_PerFileStreams::__Cr_dtor_cb96c(&raw mut (*this).generated_per_file_);
        set_CppInclude::__Cr_dtor_38c4e(&raw mut (*this).cpp_includes_);
        vector_unique_ptr_Declarable::__Cr_dtor_b90af(&raw mut (*this).declarables_);
        Ast::dtor(&raw mut (*this).ast_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).kythe_default_corpus_);
    }

    #[inline]
    pub unsafe fn ctor_GlobalContext_ref(this: *mut Self, p1: *mut Self) {
        (*this).collect_language_server_data_ = (*p1).collect_language_server_data_;
        (*this).collect_kythe_data_ = (*p1).collect_kythe_data_;
        (*this).force_assert_statements_ = (*p1).force_assert_statements_;
        (*this).annotate_ir_ = (*p1).annotate_ir_;
        (*this).output_rust_ = (*p1).output_rust_;
        (*this).torque_dwarf_ = (*p1).torque_dwarf_;
        (*this).has_kythe_inline_metadata_ = (*p1).has_kythe_inline_metadata_;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).kythe_default_corpus_,
            &raw mut (*p1).kythe_default_corpus_,
        );
        (*this).default_namespace_ = (*p1).default_namespace_;
        Ast::ctor_Ast_ref(&raw mut (*this).ast_, &raw mut (*p1).ast_);
        (*this).declarables_ = vector_unique_ptr_Declarable::__Cr_new_T_8c437(&raw mut (*p1).declarables_);
        set_CppInclude::ctor_T(&raw mut (*this).cpp_includes_, &raw mut (*p1).cpp_includes_);
        map_SourceId_PerFileStreams::ctor_T(&raw mut (*this).generated_per_file_, &raw mut (*p1).generated_per_file_);
        map_string_usize::ctor_T(&raw mut (*this).fresh_ids_, &raw mut (*p1).fresh_ids_);
        (*this).macros_for_cc_debug_output_ =
            vector_pair_TorqueMacro_ptr_SourceId::__Cr_new_T_8c437(&raw mut (*p1).macros_for_cc_debug_output_);
        set_pair_TorqueMacro_ptr_SourceId::ctor_T(
            &raw mut (*this).macros_for_cc_debug_output_set_,
            &raw mut (*p1).macros_for_cc_debug_output_set_,
        );
        (*this).instance_types_initialized_ = (*p1).instance_types_initialized_;
    }

    #[inline]
    pub unsafe fn GetDefaultNamespace() -> *mut Namespace {
        (*ContextualVariable::<Self, Self>::base_Get_43097()).default_namespace_
    }

    #[inline]
    pub unsafe fn RegisterDeclarable<T: Copy>(
        this: *mut Self,
        mut d: __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) -> *mut T
    where
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>: rt::Destroy,
    {
        let _d = rt::guard(&raw mut d);
        let ptr: *mut T = d.get();
        vector_unique_ptr_Declarable::__Cr_push_back_T_356e9(
            &raw mut (*this).declarables_,
            &mut rt::scoped(unique_ptr_Declarable::__Cr_new_T_192_5224d::<T>(&raw mut d)).0,
        );
        ptr
    }

    #[inline]
    pub unsafe fn AllDeclarables() -> *const vector_unique_ptr_Declarable {
        &raw const (*ContextualVariable::<Self, Self>::base_Get_43097()).declarables_
    }

    #[inline]
    pub unsafe fn AddCppInclude(include_path: *mut basic_string<i8>, include_selector: IncludeSelector) {
        {
            rt::temp!(t_1, CppInclude);
            set_CppInclude::insert_CppInclude_ref(
                &raw mut (*ContextualVariable::<Self, Self>::base_Get_43097()).cpp_includes_,
                {
                    let v_2 = t_1.p();
                    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).include_path, include_path);
                    (*v_2).include_selector = include_selector;
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn CppIncludes() -> *const set_CppInclude {
        &raw const (*ContextualVariable::<Self, Self>::base_Get_43097()).cpp_includes_
    }

    #[inline]
    pub unsafe fn SetCollectLanguageServerData() {
        (*ContextualVariable::<Self, Self>::base_Get_43097()).collect_language_server_data_ = true;
    }

    #[inline]
    pub unsafe fn collect_language_server_data() -> bool {
        (*ContextualVariable::<Self, Self>::base_Get_43097()).collect_language_server_data_
    }

    #[inline]
    pub unsafe fn SetCollectKytheData() {
        (*ContextualVariable::<Self, Self>::base_Get_43097()).collect_kythe_data_ = true;
    }

    #[inline]
    pub unsafe fn collect_kythe_data() -> bool {
        (*ContextualVariable::<Self, Self>::base_Get_43097()).collect_kythe_data_
    }

    #[inline]
    pub unsafe fn SetForceAssertStatements() {
        (*ContextualVariable::<Self, Self>::base_Get_43097()).force_assert_statements_ = true;
    }

    #[inline]
    pub unsafe fn force_assert_statements() -> bool {
        (*ContextualVariable::<Self, Self>::base_Get_43097()).force_assert_statements_
    }

    #[inline]
    pub unsafe fn SetAnnotateIR() { (*ContextualVariable::<Self, Self>::base_Get_43097()).annotate_ir_ = true; }

    #[inline]
    pub unsafe fn SetTorqueDwarf() { (*ContextualVariable::<Self, Self>::base_Get_43097()).torque_dwarf_ = true; }

    #[inline]
    pub unsafe fn annotate_ir() -> bool { (*ContextualVariable::<Self, Self>::base_Get_43097()).annotate_ir_ }

    #[inline]
    pub unsafe fn SetOutputRust() { (*ContextualVariable::<Self, Self>::base_Get_43097()).output_rust_ = true; }

    #[inline]
    pub unsafe fn output_rust() -> bool { (*ContextualVariable::<Self, Self>::base_Get_43097()).output_rust_ }

    #[inline]
    pub unsafe fn SetKytheInlineMetadata() {
        (*ContextualVariable::<Self, Self>::base_Get_43097()).has_kythe_inline_metadata_ = true;
    }

    #[inline]
    pub unsafe fn has_kythe_inline_metadata() -> bool {
        (*ContextualVariable::<Self, Self>::base_Get_43097()).has_kythe_inline_metadata_
    }

    #[inline]
    pub unsafe fn SetKytheDefaultCorpus(corpus: *mut basic_string<i8>) {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
            &raw mut (*ContextualVariable::<Self, Self>::base_Get_43097()).kythe_default_corpus_,
            corpus,
        );
    }

    #[inline]
    pub unsafe fn kythe_default_corpus() -> *const basic_string<i8> {
        &raw const (*ContextualVariable::<Self, Self>::base_Get_43097()).kythe_default_corpus_
    }

    #[inline]
    pub unsafe fn ast() -> *mut Ast { &raw mut (*ContextualVariable::<Self, Self>::base_Get_43097()).ast_ }

    #[inline]
    pub unsafe fn MakeUniqueName(ret: *mut basic_string<i8>, base: *const basic_string<i8>) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_1.p(), base, c"_".as_ptr());
                    t_1.live()
                },
                {
                    to_string_usize(t_2.p(), {
                        let p_3 = map_string_usize::__Cr_op_index_string_ref_96505(
                            &raw mut (*ContextualVariable::<Self, Self>::base_Get_43097()).fresh_ids_,
                            base,
                        );
                        let v_4 = *p_3;
                        *p_3 = v_4.wrapping_add(1);
                        v_4
                    });
                    t_2.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalContext_KytheInlineMetadata {
    pub begin: usize,
    pub end: usize,
    pub vname_sig: basic_string<i8>,
    pub vname_path: basic_string<i8>,
    pub source_begin: usize,
    pub source_end: usize,
    pub is_call_anchor: bool,
}

impl rt::Destroy for GlobalContext_KytheInlineMetadata {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalContext_KytheInlineMetadata) { GlobalContext_KytheInlineMetadata::dtor(this) }
}

impl GlobalContext_KytheInlineMetadata {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).begin = (*p1).begin;
        (*this).end = (*p1).end;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).vname_sig, &raw mut (*p1).vname_sig);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).vname_path, &raw mut (*p1).vname_path);
        (*this).source_begin = (*p1).source_begin;
        (*this).source_end = (*p1).source_end;
        (*this).is_call_anchor = (*p1).is_call_anchor;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).vname_path);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).vname_sig);
    }

    #[inline]
    pub unsafe fn Generates(
        ret: *mut Self,
        begin: usize,
        end: usize,
        vname_sig: *mut basic_string<i8>,
        vname_path: *mut basic_string<i8>,
    ) {
        {
            (*ret).begin = begin;
            (*ret).end = end;
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*ret).vname_sig, vname_sig);

            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*ret).vname_path, vname_path);
            (*ret).source_begin = 0;
            (*ret).source_end = 0;
            (*ret).is_call_anchor = false;
        }
    }

    #[inline]
    pub unsafe fn CallAnchor(
        ret: *mut Self,
        begin: usize,
        end: usize,
        source_begin: usize,
        source_end: usize,
        vname_path: *mut basic_string<i8>,
    ) {
        {
            (*ret).begin = begin;
            (*ret).end = end;
            <basic_string<i8>>::ctor_0(&raw mut (*ret).vname_sig, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));

            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*ret).vname_path, vname_path);
            (*ret).source_begin = source_begin;
            (*ret).source_end = source_end;
            (*ret).is_call_anchor = true;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalContext_PerFileStreams {
    pub file: SourceId,
    pub csa_headerfile: stringstream,
    pub csa_header: File,
    pub csa_header_rules: vector_KytheInlineMetadata,
    pub csa_ccfile: stringstream,
    pub csa_cc: File,
    pub csa_cc_rules: vector_KytheInlineMetadata,
    pub class_definition_ccfile: stringstream,
    pub class_definition_cc: File,
    pub required_builtin_includes: set_SourceId,
    /// With -output-rust, this one in place of the others.
    pub rust_file: stringstream,
}

impl rt::Destroy for GlobalContext_PerFileStreams {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalContext_PerFileStreams) { GlobalContext_PerFileStreams::dtor(this) }
}

impl GlobalContext_PerFileStreams {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        stringstream::dtor(&raw mut (*this).rust_file);
        set_SourceId::__Cr_dtor_e3105(&raw mut (*this).required_builtin_includes);
        File::dtor(&raw mut (*this).class_definition_cc);
        stringstream::dtor(&raw mut (*this).class_definition_ccfile);
        vector_KytheInlineMetadata::__Cr_dtor_01089(&raw mut (*this).csa_cc_rules);
        File::dtor(&raw mut (*this).csa_cc);
        stringstream::dtor(&raw mut (*this).csa_ccfile);
        vector_KytheInlineMetadata::__Cr_dtor_01089(&raw mut (*this).csa_header_rules);
        File::dtor(&raw mut (*this).csa_header);
        stringstream::dtor(&raw mut (*this).csa_headerfile);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).file = SourceId::Invalid();
        stringstream::ctor(&raw mut (*this).csa_headerfile);

        File::ctor(
            &raw mut (*this).csa_header,
            (&raw mut (*this).csa_headerfile as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );

        (*this).csa_header_rules = vector_KytheInlineMetadata::new();

        stringstream::ctor(&raw mut (*this).csa_ccfile);

        File::ctor(
            &raw mut (*this).csa_cc,
            (&raw mut (*this).csa_ccfile as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );

        (*this).csa_cc_rules = vector_KytheInlineMetadata::new();

        stringstream::ctor(&raw mut (*this).class_definition_ccfile);

        File::ctor(
            &raw mut (*this).class_definition_cc,
            (&raw mut (*this).class_definition_ccfile as *mut u8).add(offset_of!(stringstream, vptr_16))
                as *mut ostream,
        );

        set_SourceId::ctor(&raw mut (*this).required_builtin_includes);

        stringstream::ctor(&raw mut (*this).rust_file);
    }
}

impl GlobalContext {
    #[inline]
    pub unsafe fn GeneratedPerFile(file: SourceId) -> *mut GlobalContext_PerFileStreams {
        let result: *mut GlobalContext_PerFileStreams = map_SourceId_PerFileStreams::__Cr_op_index_SourceId_ref_39cc7(
            &raw mut (*ContextualVariable::<Self, Self>::base_Get_43097()).generated_per_file_,
            &raw const file,
        );
        (*result).file = file;
        result
    }

    #[inline]
    pub unsafe fn SetInstanceTypesInitialized() {
        (*ContextualVariable::<Self, Self>::base_Get_43097()).instance_types_initialized_ = true;
    }

    #[inline]
    pub unsafe fn torque_dwarf() -> bool { (*ContextualVariable::<Self, Self>::base_Get_43097()).torque_dwarf_ }

    #[inline]
    pub unsafe fn EnsureInCCDebugOutputList(macro_: *mut TorqueMacro, source: SourceId) {
        let c: *mut Self = ContextualVariable::<Self, Self>::base_Get_43097();
        let item: pair<*mut TorqueMacro, SourceId> =
            __Cr_make_pair_T_T_525_9be21::<*mut TorqueMacro, SourceId>(macro_, source);
        if set_pair_TorqueMacro_ptr_SourceId::insert_pair_TorqueMacro_ptr_SourceId_ref(
            &raw mut (*c).macros_for_cc_debug_output_set_,
            &raw const item,
        )
        .second
        {
            vector_pair_TorqueMacro_ptr_SourceId::__Cr_push_back_T_dbd19(
                &raw mut (*c).macros_for_cc_debug_output_,
                item,
            );
        }
    }

    #[inline]
    pub unsafe fn AllMacrosForCCDebugOutput() -> *const vector_pair_TorqueMacro_ptr_SourceId {
        &raw const (*ContextualVariable::<Self, Self>::base_Get_43097()).macros_for_cc_debug_output_
    }
}

pub unsafe fn RegisterDeclarable<T: Copy>(mut d: __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>) -> *mut T
where
    __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>: rt::Destroy,
{
    let _d = rt::guard(&raw mut d);
    GlobalContext::RegisterDeclarable::<T>(
        ContextualVariable::<GlobalContext, GlobalContext>::base_Get_43097(),
        __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new(&raw mut d),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TargetArchitecture {
    pub tagged_size_: usize,
    pub raw_ptr_size_: usize,
    pub smi_tag_and_shift_size_: i32,
    pub external_ptr_size_: usize,
    pub cppheap_ptr_size_: usize,
    pub trusted_ptr_size_: usize,
}

impl TargetArchitecture {
    #[inline]
    pub unsafe fn TaggedSize() -> usize { (*ContextualVariable::<Self, Self>::base_Get_27c9d()).tagged_size_ }

    #[inline]
    pub unsafe fn RawPtrSize() -> usize { (*ContextualVariable::<Self, Self>::base_Get_27c9d()).raw_ptr_size_ }

    #[inline]
    pub unsafe fn ExternalPointerSize() -> usize {
        (*ContextualVariable::<Self, Self>::base_Get_27c9d()).external_ptr_size_
    }

    #[inline]
    pub unsafe fn CppHeapPointerSize() -> usize {
        (*ContextualVariable::<Self, Self>::base_Get_27c9d()).cppheap_ptr_size_
    }

    #[inline]
    pub unsafe fn TrustedPointerSize() -> usize {
        (*ContextualVariable::<Self, Self>::base_Get_27c9d()).trusted_ptr_size_
    }

    #[inline]
    pub unsafe fn ProtectedPointerSize() -> usize { Self::TaggedSize() }

    #[inline]
    pub unsafe fn SmiTagAndShiftSize() -> i32 {
        (*ContextualVariable::<Self, Self>::base_Get_27c9d()).smi_tag_and_shift_size_
    }
}
