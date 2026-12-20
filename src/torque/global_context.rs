// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/global-context.cc, src/torque/global-context.h

use crate::include::v8_internal::{PlatformSmiTagging, SMI_SHIFT_SIZE, SMI_TAG_SIZE};
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering};
use crate::lib::functional::LtWithA;
use crate::lib::map::{MapPerFileStreams, MapUsizeString};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::ostream::ostream;
use crate::lib::set::{SetCppInclude, SetSourceId, SetTorqueMacro};
use crate::lib::sstream::stringstream;
use crate::lib::string::{add, add_copy_copy_str, cmp, eq, string};
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::{VectorDeclarable, VectorTorqueMacro, vector};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::lazy_instance::Construct;
use crate::src::common::globals::{
    CPP_HEAP_POINTER_SLOT_SIZE, EXTERNAL_POINTER_SLOT_SIZE, SYSTEM_POINTER_SIZE, TAGGED_SIZE, TRUSTED_POINTER_SIZE,
};
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::torque::ast::{Ast, IncludeSelector};
use crate::src::torque::copies::lib::memory::make_unique_namespace;
use crate::src::torque::cpp_builder::File;
use crate::src::torque::declarable::{CurrentScope, Declarable, Namespace, Scope, TorqueMacro};
use crate::src::torque::source_positions::{
    CurrentSourceFile, CurrentSourcePosition, LineAndColumn, SourceId, SourcePosition,
};
use crate::src::torque::utils::BASE_NAMESPACE_NAME;
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppInclude {
    pub include_path: string,
    pub include_selector: IncludeSelector,
}

impl CppInclude {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            include_path: string::new_move(&raw mut (*other).include_path),
            include_selector: (*other).include_selector,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).include_path); }
}

rt::forward!(CppInclude as NewWithZone<*mut CppInclude, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(CppInclude as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl CppInclude {
    #[inline]
    pub unsafe fn csa_selected(this: *const Self) -> bool {
        matches!((*this).include_selector, IncludeSelector::CSA | IncludeSelector::Any)
    }
}

impl rt::Destroy for CppInclude {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppInclude) { CppInclude::destroy(this) }
}

#[inline]
pub unsafe fn lt(lhs: *const CppInclude, rhs: *const CppInclude) -> bool {
    if eq(&raw const (*lhs).include_path, &raw const (*rhs).include_path) {
        return ((*lhs).include_selector as i32) < (*rhs).include_selector as i32;
    }
    lt_strong_ordering(
        cmp(&raw const (*lhs).include_path, &raw const (*rhs).include_path),
        CmpUnspecifiedParam { _empty: 0 },
    )
}

rt::forward!(*const CppInclude as LtWithA: lt(lhs: Self, rhs: Self) -> bool = lt);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalContext {
    pub collect_language_server_data: bool,
    pub collect_kythe_data: bool,
    pub force_assert_statements: bool,
    pub annotate_ir: bool,
    pub output_rust: bool,
    pub torque_dwarf: bool,
    pub has_kythe_inline_metadata: bool,
    pub kythe_default_corpus: string,
    pub default_namespace: *mut Namespace,
    pub ast: Ast,
    pub declarables: VectorDeclarable,
    pub cpp_includes: SetCppInclude,
    pub generated_per_file: MapPerFileStreams,
    pub fresh_ids: MapUsizeString,
    pub macros_for_cc_debug_output: VectorTorqueMacro,
    pub macros_for_cc_debug_output_set: SetTorqueMacro,
    pub instance_types_initialized: bool,
}

impl GlobalContext {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SetTorqueMacro::destroy_5(&raw mut (*this).macros_for_cc_debug_output_set);
        VectorTorqueMacro::destroy_3(&raw mut (*this).macros_for_cc_debug_output);
        MapUsizeString::destroy_4(&raw mut (*this).fresh_ids);
        MapPerFileStreams::destroy_7(&raw mut (*this).generated_per_file);
        SetCppInclude::destroy_4(&raw mut (*this).cpp_includes);
        VectorDeclarable::destroy_4(&raw mut (*this).declarables);
        Ast::destroy(&raw mut (*this).ast);
        string::destroy(&raw mut (*this).kythe_default_corpus);
    }
}

rt::forward!(GlobalContext as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KytheInlineMetadata {
    pub begin: usize,
    pub end: usize,
    pub vname_sig: string,
    pub vname_path: string,
    pub source_begin: usize,
    pub source_end: usize,
    pub is_call_anchor: bool,
}

impl KytheInlineMetadata {
    #[inline]
    pub unsafe fn generates(ret: *mut Self, begin: usize, end: usize, vname_sig: *mut string, vname_path: *mut string) {
        *ret = Self {
            begin,
            end,
            vname_sig: string::new_move(vname_sig),
            vname_path: string::new_move(vname_path),
            source_begin: 0,
            source_end: 0,
            is_call_anchor: false,
        };
    }

    #[inline]
    pub unsafe fn call_anchor(
        ret: *mut Self,
        begin: usize,
        end: usize,
        source_begin: usize,
        source_end: usize,
        vname_path: *mut string,
    ) {
        *ret = Self {
            begin,
            end,
            vname_sig: string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>)),
            vname_path: string::new_move(vname_path),
            source_begin,
            source_end,
            is_call_anchor: true,
        };
    }
}

impl rt::Destroy for KytheInlineMetadata {
    #[inline(always)]
    unsafe fn destroy(this: *mut KytheInlineMetadata) { KytheInlineMetadata::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerFileStreams {
    pub file: SourceId,
    pub csa_headerfile: stringstream,
    pub csa_header: File,
    pub csa_header_rules: vector<KytheInlineMetadata, allocator<KytheInlineMetadata>>,
    pub csa_ccfile: stringstream,
    pub csa_cc: File,
    pub csa_cc_rules: vector<KytheInlineMetadata, allocator<KytheInlineMetadata>>,
    pub class_definition_ccfile: stringstream,
    pub class_definition_cc: File,
    pub required_builtin_includes: SetSourceId,
    /// With -output-rust, this one in place of the others.
    pub rust_file: stringstream,
}

impl PerFileStreams {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).file = SourceId::invalid();
        stringstream::construct(&raw mut (*this).csa_headerfile);

        File::construct(
            &raw mut (*this).csa_header,
            (&raw mut (*this).csa_headerfile as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );

        (*this).csa_header_rules = vector::<KytheInlineMetadata, allocator<KytheInlineMetadata>>::new();

        stringstream::construct(&raw mut (*this).csa_ccfile);

        File::construct(
            &raw mut (*this).csa_cc,
            (&raw mut (*this).csa_ccfile as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );

        (*this).csa_cc_rules = vector::<KytheInlineMetadata, allocator<KytheInlineMetadata>>::new();

        stringstream::construct(&raw mut (*this).class_definition_ccfile);

        File::construct(
            &raw mut (*this).class_definition_cc,
            (&raw mut (*this).class_definition_ccfile as *mut u8).add(offset_of!(stringstream, vptr_16))
                as *mut ostream,
        );

        SetSourceId::construct(&raw mut (*this).required_builtin_includes);

        stringstream::construct(&raw mut (*this).rust_file);
    }
}

impl rt::Destroy for PerFileStreams {
    #[inline(always)]
    unsafe fn destroy(this: *mut PerFileStreams) { PerFileStreams::destroy(this) }
}

impl GlobalContext {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).collect_language_server_data = (*other).collect_language_server_data;
        (*this).collect_kythe_data = (*other).collect_kythe_data;
        (*this).force_assert_statements = (*other).force_assert_statements;
        (*this).annotate_ir = (*other).annotate_ir;
        (*this).output_rust = (*other).output_rust;
        (*this).torque_dwarf = (*other).torque_dwarf;
        (*this).has_kythe_inline_metadata = (*other).has_kythe_inline_metadata;
        (*this).kythe_default_corpus = string::new_move(&raw mut (*other).kythe_default_corpus);
        (*this).default_namespace = (*other).default_namespace;
        Ast::construct_move(&raw mut (*this).ast, &raw mut (*other).ast);
        (*this).declarables = VectorDeclarable::new_move(&raw mut (*other).declarables);
        SetCppInclude::construct_move(&raw mut (*this).cpp_includes, &raw mut (*other).cpp_includes);
        MapPerFileStreams::construct_move(&raw mut (*this).generated_per_file, &raw mut (*other).generated_per_file);
        MapUsizeString::construct_move(&raw mut (*this).fresh_ids, &raw mut (*other).fresh_ids);
        (*this).macros_for_cc_debug_output = VectorTorqueMacro::new_move(&raw mut (*other).macros_for_cc_debug_output);
        SetTorqueMacro::construct_move(
            &raw mut (*this).macros_for_cc_debug_output_set,
            &raw mut (*other).macros_for_cc_debug_output_set,
        );
        (*this).instance_types_initialized = (*other).instance_types_initialized;
    }

    #[inline]
    pub unsafe fn get_default_namespace() -> *mut Namespace {
        (*ContextualVariable::<Self, Self>::get()).default_namespace
    }

    #[inline]
    pub unsafe fn register_declarable<T: Copy>(this: *mut Self, mut d: unique_ptr<T, default_delete<T>>) -> *mut T
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
    {
        let _d = rt::guard(&raw mut d);
        let ptr: *mut T = d.get();
        VectorDeclarable::push_back_move_5(
            &raw mut (*this).declarables,
            &mut rt::scoped(unique_ptr::<Declarable, default_delete<Declarable>>::from_unique_ptr::<
                unique_ptr<T, default_delete<T>>,
                T,
            >(&raw mut d))
            .0,
        );
        ptr
    }

    #[inline]
    pub unsafe fn all_declarables() -> *const VectorDeclarable {
        &raw const (*ContextualVariable::<Self, Self>::get()).declarables
    }

    #[inline]
    pub unsafe fn add_cpp_include(include_path: *mut string, include_selector: IncludeSelector) {
        SetCppInclude::insert(
            &raw mut (*ContextualVariable::<Self, Self>::get()).cpp_includes,
            &mut rt::scoped({
                let mut v = rt::room!(CppInclude);
                v.include_path = string::new_move(include_path);
                v.include_selector = include_selector;
                v
            })
            .0,
        );
    }

    #[inline]
    pub unsafe fn cpp_includes() -> *const SetCppInclude {
        &raw const (*ContextualVariable::<Self, Self>::get()).cpp_includes
    }

    #[inline]
    pub unsafe fn set_collect_language_server_data() {
        (*ContextualVariable::<Self, Self>::get()).collect_language_server_data = true;
    }

    #[inline]
    pub unsafe fn collect_language_server_data() -> bool {
        (*ContextualVariable::<Self, Self>::get()).collect_language_server_data
    }

    #[inline]
    pub unsafe fn set_collect_kythe_data() { (*ContextualVariable::<Self, Self>::get()).collect_kythe_data = true; }

    #[inline]
    pub unsafe fn collect_kythe_data() -> bool { (*ContextualVariable::<Self, Self>::get()).collect_kythe_data }

    #[inline]
    pub unsafe fn set_force_assert_statements() {
        (*ContextualVariable::<Self, Self>::get()).force_assert_statements = true;
    }

    #[inline]
    pub unsafe fn force_assert_statements() -> bool {
        (*ContextualVariable::<Self, Self>::get()).force_assert_statements
    }

    #[inline]
    pub unsafe fn set_annotate_ir() { (*ContextualVariable::<Self, Self>::get()).annotate_ir = true; }

    #[inline]
    pub unsafe fn set_torque_dwarf() { (*ContextualVariable::<Self, Self>::get()).torque_dwarf = true; }

    #[inline]
    pub unsafe fn annotate_ir() -> bool { (*ContextualVariable::<Self, Self>::get()).annotate_ir }

    #[inline]
    pub unsafe fn set_output_rust() { (*ContextualVariable::<Self, Self>::get()).output_rust = true; }

    #[inline]
    pub unsafe fn output_rust() -> bool { (*ContextualVariable::<Self, Self>::get()).output_rust }

    #[inline]
    pub unsafe fn set_kythe_inline_metadata() {
        (*ContextualVariable::<Self, Self>::get()).has_kythe_inline_metadata = true;
    }

    #[inline]
    pub unsafe fn has_kythe_inline_metadata() -> bool {
        (*ContextualVariable::<Self, Self>::get()).has_kythe_inline_metadata
    }

    #[inline]
    pub unsafe fn set_kythe_default_corpus(corpus: *mut string) {
        string::assign_move(&raw mut (*ContextualVariable::<Self, Self>::get()).kythe_default_corpus, corpus);
    }

    #[inline]
    pub unsafe fn kythe_default_corpus() -> *const string {
        &raw const (*ContextualVariable::<Self, Self>::get()).kythe_default_corpus
    }

    #[inline]
    pub unsafe fn ast() -> *mut Ast { &raw mut (*ContextualVariable::<Self, Self>::get()).ast }

    #[inline]
    pub unsafe fn make_unique_name(ret: *mut string, base: *const string) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add(
                ret,
                {
                    add_copy_copy_str(t.p(), base, c"_".as_ptr());
                    t.live()
                },
                {
                    to_string_usize(t_2.p(), {
                        let p = MapUsizeString::index_copy_string_2(
                            &raw mut (*ContextualVariable::<Self, Self>::get()).fresh_ids,
                            base,
                        );
                        let v = *p;
                        *p = v.wrapping_add(1);
                        v
                    });
                    t_2.live()
                },
            );
        }
    }
}

impl KytheInlineMetadata {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            begin: (*other).begin,
            end: (*other).end,
            vname_sig: string::new_move(&raw mut (*other).vname_sig),
            vname_path: string::new_move(&raw mut (*other).vname_path),
            source_begin: (*other).source_begin,
            source_end: (*other).source_end,
            is_call_anchor: (*other).is_call_anchor,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).vname_path);
        string::destroy(&raw mut (*this).vname_sig);
    }
}

impl PerFileStreams {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        stringstream::destroy(&raw mut (*this).rust_file);
        SetSourceId::destroy_6(&raw mut (*this).required_builtin_includes);
        File::destroy(&raw mut (*this).class_definition_cc);
        stringstream::destroy(&raw mut (*this).class_definition_ccfile);
        vector::<KytheInlineMetadata, allocator<KytheInlineMetadata>>::destroy_4(&raw mut (*this).csa_cc_rules);
        File::destroy(&raw mut (*this).csa_cc);
        stringstream::destroy(&raw mut (*this).csa_ccfile);
        vector::<KytheInlineMetadata, allocator<KytheInlineMetadata>>::destroy_4(&raw mut (*this).csa_header_rules);
        File::destroy(&raw mut (*this).csa_header);
        stringstream::destroy(&raw mut (*this).csa_headerfile);
    }
}

impl GlobalContext {
    #[inline]
    pub unsafe fn generated_per_file(file: SourceId) -> *mut PerFileStreams {
        let result: *mut PerFileStreams = MapPerFileStreams::index_copy_source_id(
            &raw mut (*ContextualVariable::<Self, Self>::get()).generated_per_file,
            &raw const file,
        );
        (*result).file = file;
        result
    }

    #[inline]
    pub unsafe fn set_instance_types_initialized() {
        (*ContextualVariable::<Self, Self>::get()).instance_types_initialized = true;
    }

    #[inline]
    pub unsafe fn torque_dwarf() -> bool { (*ContextualVariable::<Self, Self>::get()).torque_dwarf }

    #[inline]
    pub unsafe fn ensure_in_cc_debug_output_list(macro_: *mut TorqueMacro, source: SourceId) {
        let c: *mut Self = ContextualVariable::<Self, Self>::get();
        let item: pair<*mut TorqueMacro, SourceId> = make_pair::<*mut TorqueMacro, SourceId>(macro_, source);
        if SetTorqueMacro::insert_copy_torque_macro(&raw mut (*c).macros_for_cc_debug_output_set, &raw const item)
            .second
        {
            VectorTorqueMacro::push_back_copy_5(&raw mut (*c).macros_for_cc_debug_output, item);
        }
    }

    #[inline]
    pub unsafe fn all_macros_for_cc_debug_output() -> *const VectorTorqueMacro {
        &raw const (*ContextualVariable::<Self, Self>::get()).macros_for_cc_debug_output
    }
}

impl rt::Destroy for GlobalContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalContext) { GlobalContext::destroy(this) }
}

rt::forward!(GlobalContext as ConstructMove<*mut GlobalContext, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(KytheInlineMetadata as NewWithZone<*mut KytheInlineMetadata, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(KytheInlineMetadata as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(PerFileStreams as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(PerFileStreams as Construct: construct(this: *mut Self) = Self::construct);

pub unsafe fn register_declarable<T: Copy>(mut d: unique_ptr<T, default_delete<T>>) -> *mut T
where
    unique_ptr<T, default_delete<T>>: rt::Destroy,
{
    let _d = rt::guard(&raw mut d);
    GlobalContext::register_declarable::<T>(
        ContextualVariable::<GlobalContext, GlobalContext>::get(),
        unique_ptr::<T, default_delete<T>>::new_move(&raw mut d),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TargetArchitecture {
    pub tagged_size: usize,
    pub raw_ptr_size: usize,
    pub smi_tag_and_shift_size: i32,
    pub external_ptr_size: usize,
    pub cppheap_ptr_size: usize,
    pub trusted_ptr_size: usize,
}

impl TargetArchitecture {
    #[inline]
    pub unsafe fn tagged_size() -> usize { (*ContextualVariable::<Self, Self>::get()).tagged_size }

    #[inline]
    pub unsafe fn raw_ptr_size() -> usize { (*ContextualVariable::<Self, Self>::get()).raw_ptr_size }

    #[inline]
    pub unsafe fn external_pointer_size() -> usize { (*ContextualVariable::<Self, Self>::get()).external_ptr_size }

    #[inline]
    pub unsafe fn cpp_heap_pointer_size() -> usize { (*ContextualVariable::<Self, Self>::get()).cppheap_ptr_size }

    #[inline]
    pub unsafe fn trusted_pointer_size() -> usize { (*ContextualVariable::<Self, Self>::get()).trusted_ptr_size }

    #[inline]
    pub unsafe fn protected_pointer_size() -> usize { Self::tagged_size() }

    #[inline]
    pub unsafe fn smi_tag_and_shift_size() -> i32 { (*ContextualVariable::<Self, Self>::get()).smi_tag_and_shift_size }
}

impl GlobalContext {
    pub unsafe fn construct(this: *mut Self, ast: *mut Ast) {
        (*this).collect_language_server_data = false;
        (*this).collect_kythe_data = false;
        (*this).force_assert_statements = false;
        (*this).annotate_ir = false;
        (*this).output_rust = false;
        (*this).torque_dwarf = false;
        (*this).has_kythe_inline_metadata = false;
        (*this).kythe_default_corpus = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));

        Ast::construct_move(&raw mut (*this).ast, ast);

        (*this).declarables = VectorDeclarable::new();

        SetCppInclude::construct(&raw mut (*this).cpp_includes);

        MapPerFileStreams::construct(&raw mut (*this).generated_per_file);

        MapUsizeString::construct(&raw mut (*this).fresh_ids);

        (*this).macros_for_cc_debug_output = VectorTorqueMacro::new();

        SetTorqueMacro::construct(&raw mut (*this).macros_for_cc_debug_output_set);

        (*this).instance_types_initialized = false;
        rt::local!(current_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_from_mutrtcvoid(
            current_scope,
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        let _current_scope = rt::guard(current_scope);
        rt::local!(current_source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
            current_source_position,
            &mut SourcePosition {
                source: *ContextualVariable::<CurrentSourceFile, SourceId>::get(),
                start: LineAndColumn::invalid(),
                end: LineAndColumn::invalid(),
            },
        );
        let _current_source_position = rt::guard(current_source_position);
        (*this).default_namespace =
            Self::register_declarable::<Namespace>(this, make_unique_namespace(*BASE_NAMESPACE_NAME.p()));
    }
}

impl TargetArchitecture {
    pub unsafe fn construct(this: *mut Self, force_32bit: bool) {
        (*this).tagged_size = if force_32bit { size_of::<i32>() } else { TAGGED_SIZE as usize };
        (*this).raw_ptr_size = if force_32bit { size_of::<i32>() } else { SYSTEM_POINTER_SIZE as usize };
        (*this).smi_tag_and_shift_size =
            SMI_TAG_SIZE + if force_32bit { PlatformSmiTagging::SMI_SHIFT_SIZE as i32 } else { SMI_SHIFT_SIZE };
        (*this).external_ptr_size = if force_32bit { size_of::<i32>() } else { EXTERNAL_POINTER_SLOT_SIZE as usize };
        (*this).cppheap_ptr_size = if force_32bit { size_of::<i32>() } else { CPP_HEAP_POINTER_SLOT_SIZE as usize };
        (*this).trusted_ptr_size = if force_32bit { size_of::<i32>() } else { TRUSTED_POINTER_SIZE as usize };
    }
}
