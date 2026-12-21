// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/global-context.cc, src/torque/global-context.h

use crate::include::v8_internal::{PlatformSmiTagging, SMI_SHIFT_SIZE, SMI_TAG_SIZE};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering};
use crate::lib::functional::Lt;
use crate::lib::map::{MapPerFileStreams, MapUsizeString};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::set::{SetCppInclude, SetSourceId, SetTorqueMacro};
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_string_copy, add_string_string, cmp, eq, string};
use crate::lib::tree::TreeNodeSourceIdTorqueMacro;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::{VectorDeclarable, VectorTorqueMacro, vector};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::common::globals::{
    CPP_HEAP_POINTER_SLOT_SIZE, EXTERNAL_POINTER_SLOT_SIZE, SYSTEM_POINTER_SIZE, TAGGED_SIZE, TRUSTED_POINTER_SIZE,
};
use crate::src::torque::ast::{Ast, IncludeSelector};
use crate::src::torque::copies::lib::memory::make_unique_namespace_str;
use crate::src::torque::cpp_builder::File;
use crate::src::torque::declarable::{CurrentScope, Declarable, Namespace, Scope, TorqueMacro};
use crate::src::torque::source_positions::{
    CurrentSourceFile, CurrentSourcePosition, LineAndColumn, SourceId, SourcePosition,
};
use crate::src::torque::utils::BASE_NAMESPACE_NAME;
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppInclude {
    pub include_path: string,
    pub include_selector: IncludeSelector,
}

impl CppInclude {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { include_path: string::new_move(other.include_path.p()), include_selector: other.include_selector }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.include_path.destroy(); }
}

rt::forward!(CppInclude as NewWithZone<Ptr<CppInclude>, false, (), (), (), false>: new(other: Ptr<CppInclude>) -> Self = Self::new_move);

impl CppInclude {
    #[inline]
    pub unsafe fn csa_selected(&self) -> bool {
        matches!(self.include_selector, IncludeSelector::CSA | IncludeSelector::Any)
    }
}

impl rt::Destroy for CppInclude {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppInclude) { CppInclude::destroy(&*this) }
}

#[inline]
pub unsafe fn lt(lhs: Ptr<CppInclude>, rhs: Ptr<CppInclude>) -> bool {
    if eq(lhs.include_path.p(), rhs.include_path.p()) {
        return (lhs.include_selector as i32) < rhs.include_selector as i32;
    }
    lt_strong_ordering(cmp(lhs.include_path.p(), rhs.include_path.p()), CmpUnspecifiedParam { _empty: 0 })
}

rt::forward!(Ptr<CppInclude> as Lt: lt(lhs: Self, rhs: Self) -> bool = lt);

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
    pub default_namespace: Ptr<Namespace>,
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
    pub unsafe fn destroy(&self) {
        self.macros_for_cc_debug_output_set.destroy_5();
        self.macros_for_cc_debug_output.destroy_3();
        self.fresh_ids.destroy_2();
        self.generated_per_file.destroy_2();
        self.cpp_includes.destroy_4();
        self.declarables.destroy_4();
        self.ast.destroy();
        self.kythe_default_corpus.destroy();
    }
}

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
    pub unsafe fn generates(ret: Ptr<Self>, begin: usize, end: usize, vname_sig: Ptr<string>, vname_path: Ptr<string>) {
        *ret.m() = Self {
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
        ret: Ptr<Self>,
        begin: usize,
        end: usize,
        source_begin: usize,
        source_end: usize,
        vname_path: Ptr<string>,
    ) {
        *ret.m() = Self {
            begin,
            end,
            vname_sig: string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)),
            vname_path: string::new_move(vname_path),
            source_begin,
            source_end,
            is_call_anchor: true,
        };
    }
}

impl rt::Destroy for KytheInlineMetadata {
    #[inline(always)]
    unsafe fn destroy(this: *mut KytheInlineMetadata) { KytheInlineMetadata::destroy(&*this) }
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
    pub unsafe fn construct(&self) {
        self.m().file = SourceId::invalid();
        self.csa_headerfile.construct();

        self.csa_header.construct(self.csa_headerfile.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());

        self.m().csa_header_rules = vector::<KytheInlineMetadata, allocator<KytheInlineMetadata>>::new();

        self.csa_ccfile.construct();

        self.csa_cc.construct(self.csa_ccfile.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());

        self.m().csa_cc_rules = vector::<KytheInlineMetadata, allocator<KytheInlineMetadata>>::new();

        self.class_definition_ccfile.construct();

        self.class_definition_cc
            .construct(self.class_definition_ccfile.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());

        self.required_builtin_includes.construct();

        self.rust_file.construct();
    }
}

impl rt::Destroy for PerFileStreams {
    #[inline(always)]
    unsafe fn destroy(this: *mut PerFileStreams) { PerFileStreams::destroy(&*this) }
}

impl GlobalContext {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().collect_language_server_data = other.collect_language_server_data;
        self.m().collect_kythe_data = other.collect_kythe_data;
        self.m().force_assert_statements = other.force_assert_statements;
        self.m().annotate_ir = other.annotate_ir;
        self.m().output_rust = other.output_rust;
        self.m().torque_dwarf = other.torque_dwarf;
        self.m().has_kythe_inline_metadata = other.has_kythe_inline_metadata;
        self.m().kythe_default_corpus = string::new_move(other.kythe_default_corpus.p());
        self.m().default_namespace = other.default_namespace;
        self.ast.construct_move(other.ast.p());
        self.m().declarables = VectorDeclarable::new_move(other.declarables.p());
        self.cpp_includes.construct_move(other.cpp_includes.p());
        self.generated_per_file.construct_move(other.generated_per_file.p());
        self.fresh_ids.construct_move(other.fresh_ids.p());
        self.m().macros_for_cc_debug_output = VectorTorqueMacro::new_move(other.macros_for_cc_debug_output.p());
        self.macros_for_cc_debug_output_set.construct_move(other.macros_for_cc_debug_output_set.p());
        self.m().instance_types_initialized = other.instance_types_initialized;
    }

    #[inline]
    pub unsafe fn get_default_namespace() -> Ptr<Namespace> {
        ContextualVariable::<Self, Self>::get().default_namespace
    }

    #[inline]
    pub unsafe fn register_declarable<T: Copy>(&self, mut d: unique_ptr<T, default_delete<T>>) -> Ptr<T>
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
    {
        let _d = rt::guard(d.p());
        let ptr: Ptr<T> = d.get();
        self.declarables.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<Declarable, default_delete<Declarable>>::from_unique_ptr(d.p())).0,
        ));
        ptr
    }

    #[inline]
    pub unsafe fn all_declarables() -> Ptr<VectorDeclarable> { ContextualVariable::<Self, Self>::get().declarables.p() }

    #[inline]
    pub unsafe fn add_cpp_include(include_path: Ptr<string>, include_selector: IncludeSelector) {
        ContextualVariable::<Self, Self>::get().cpp_includes.insert_cpp_include(Ptr::to(
            &mut rt::scoped({
                let mut v = rt::room!(CppInclude);
                v.include_path = string::new_move(include_path);
                v.include_selector = include_selector;
                v
            })
            .0,
        ));
    }

    #[inline]
    pub unsafe fn cpp_includes() -> Ptr<SetCppInclude> { ContextualVariable::<Self, Self>::get().cpp_includes.p() }

    #[inline]
    pub unsafe fn set_collect_language_server_data() {
        ContextualVariable::<Self, Self>::get().m().collect_language_server_data = true;
    }

    #[inline]
    pub unsafe fn collect_language_server_data() -> bool {
        ContextualVariable::<Self, Self>::get().collect_language_server_data
    }

    #[inline]
    pub unsafe fn set_collect_kythe_data() { ContextualVariable::<Self, Self>::get().m().collect_kythe_data = true; }

    #[inline]
    pub unsafe fn collect_kythe_data() -> bool { ContextualVariable::<Self, Self>::get().collect_kythe_data }

    #[inline]
    pub unsafe fn set_force_assert_statements() {
        ContextualVariable::<Self, Self>::get().m().force_assert_statements = true;
    }

    #[inline]
    pub unsafe fn force_assert_statements() -> bool { ContextualVariable::<Self, Self>::get().force_assert_statements }

    #[inline]
    pub unsafe fn set_annotate_ir() { ContextualVariable::<Self, Self>::get().m().annotate_ir = true; }

    #[inline]
    pub unsafe fn set_torque_dwarf() { ContextualVariable::<Self, Self>::get().m().torque_dwarf = true; }

    #[inline]
    pub unsafe fn annotate_ir() -> bool { ContextualVariable::<Self, Self>::get().annotate_ir }

    #[inline]
    pub unsafe fn set_output_rust() { ContextualVariable::<Self, Self>::get().m().output_rust = true; }

    #[inline]
    pub unsafe fn output_rust() -> bool { ContextualVariable::<Self, Self>::get().output_rust }

    #[inline]
    pub unsafe fn set_kythe_inline_metadata() {
        ContextualVariable::<Self, Self>::get().m().has_kythe_inline_metadata = true;
    }

    #[inline]
    pub unsafe fn has_kythe_inline_metadata() -> bool {
        ContextualVariable::<Self, Self>::get().has_kythe_inline_metadata
    }

    #[inline]
    pub unsafe fn set_kythe_default_corpus(corpus: Ptr<string>) {
        ContextualVariable::<Self, Self>::get().kythe_default_corpus.assign_move(corpus);
    }

    #[inline]
    pub unsafe fn kythe_default_corpus() -> Ptr<string> {
        ContextualVariable::<Self, Self>::get().kythe_default_corpus.p()
    }

    #[inline]
    pub unsafe fn ast() -> Ptr<Ast> { ContextualVariable::<Self, Self>::get().ast.p() }

    #[inline]
    pub unsafe fn make_unique_name(ret: Ptr<string>, base: Ptr<string>) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_string_string(
                ret,
                {
                    add_string_copy(t.p(), base, c"_".p());
                    t.live()
                },
                {
                    to_string_usize(t_2.p().raw(), {
                        let p = ContextualVariable::<Self, Self>::get().fresh_ids.index_copy_string(base);
                        let v = *p;
                        *p.m() = v.wrapping_add(1);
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
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            begin: other.begin,
            end: other.end,
            vname_sig: string::new_move(other.vname_sig.p()),
            vname_path: string::new_move(other.vname_path.p()),
            source_begin: other.source_begin,
            source_end: other.source_end,
            is_call_anchor: other.is_call_anchor,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.vname_path.destroy();
        self.vname_sig.destroy();
    }
}

impl PerFileStreams {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.rust_file.destroy();
        self.required_builtin_includes.destroy_6();
        self.class_definition_cc.destroy();
        self.class_definition_ccfile.destroy();
        self.csa_cc_rules.destroy_4();
        self.csa_cc.destroy();
        self.csa_ccfile.destroy();
        self.csa_header_rules.destroy_4();
        self.csa_header.destroy();
        self.csa_headerfile.destroy();
    }
}

impl GlobalContext {
    #[inline]
    pub unsafe fn generated_per_file(file: SourceId) -> Ptr<PerFileStreams> {
        let result: Ptr<PerFileStreams> =
            ContextualVariable::<Self, Self>::get().generated_per_file.index_copy_4(file.p());
        result.m().file = file;
        result
    }

    #[inline]
    pub unsafe fn set_instance_types_initialized() {
        // DCHECK(!Get().instance_types_initialized);
        ContextualVariable::<Self, Self>::get().m().instance_types_initialized = true;
    }

    #[inline]
    pub unsafe fn torque_dwarf() -> bool { ContextualVariable::<Self, Self>::get().torque_dwarf }

    #[inline]
    pub unsafe fn ensure_in_cc_debug_output_list(macro_: Ptr<TorqueMacro>, source: SourceId) {
        let c: Ptr<Self> = ContextualVariable::<Self, Self>::get();
        let item: pair<Ptr<TorqueMacro>, SourceId> =
            make_pair::<Ptr<Ptr<TorqueMacro>>, Ptr<SourceId>, _, _, Ptr<TorqueMacro>, SourceId>(macro_, source);
        if c.macros_for_cc_debug_output_set.insert_copy_5::<TreeNodeSourceIdTorqueMacro>(item.p()).second {
            c.macros_for_cc_debug_output.push_back_copy_4(item);
        }
    }

    #[inline]
    pub unsafe fn all_macros_for_cc_debug_output() -> Ptr<VectorTorqueMacro> {
        ContextualVariable::<Self, Self>::get().macros_for_cc_debug_output.p()
    }
}

impl rt::Destroy for GlobalContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalContext) { GlobalContext::destroy(&*this) }
}

rt::forward!(KytheInlineMetadata as NewWithZone<Ptr<KytheInlineMetadata>, false, (), (), (), false>: new(other: Ptr<KytheInlineMetadata>) -> Self = Self::new_move);

pub unsafe fn register_declarable<T: Copy>(mut d: unique_ptr<T, default_delete<T>>) -> Ptr<T>
where
    unique_ptr<T, default_delete<T>>: rt::Destroy,
{
    let _d = rt::guard(d.p());
    ContextualVariable::<GlobalContext, GlobalContext>::get().register_declarable::<T>(unique_ptr::new_move(d.p()))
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
    pub unsafe fn tagged_size() -> usize { ContextualVariable::<Self, Self>::get().tagged_size }

    #[inline]
    pub unsafe fn raw_ptr_size() -> usize { ContextualVariable::<Self, Self>::get().raw_ptr_size }

    #[inline]
    pub unsafe fn external_pointer_size() -> usize { ContextualVariable::<Self, Self>::get().external_ptr_size }

    #[inline]
    pub unsafe fn cpp_heap_pointer_size() -> usize { ContextualVariable::<Self, Self>::get().cppheap_ptr_size }

    #[inline]
    pub unsafe fn trusted_pointer_size() -> usize { ContextualVariable::<Self, Self>::get().trusted_ptr_size }

    #[inline]
    pub unsafe fn protected_pointer_size() -> usize { Self::tagged_size() }

    #[inline]
    pub unsafe fn smi_tag_and_shift_size() -> i32 { ContextualVariable::<Self, Self>::get().smi_tag_and_shift_size }
}

impl GlobalContext {
    pub unsafe fn construct(&self, ast: Ptr<Ast>) {
        self.m().collect_language_server_data = false;
        self.m().collect_kythe_data = false;
        self.m().force_assert_statements = false;
        self.m().annotate_ir = false;
        self.m().output_rust = false;
        self.m().torque_dwarf = false;
        self.m().has_kythe_inline_metadata = false;
        self.m().kythe_default_corpus = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));

        self.ast.construct_move(ast);

        self.m().declarables = VectorDeclarable::new();

        self.cpp_includes.construct();

        self.generated_per_file.construct();

        self.fresh_ids.construct();

        self.m().macros_for_cc_debug_output = VectorTorqueMacro::new();

        self.macros_for_cc_debug_output_set.construct();

        self.m().instance_types_initialized = false;
        rt::local!(current_scope, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
        current_scope.construct_from_ptrrtcvoid(Ptr::to(&mut Ptr::null()));
        let _current_scope = rt::guard(current_scope);
        rt::local!(current_source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        current_source_position.construct(Ptr::to(&mut SourcePosition {
            source: *ContextualVariable::<CurrentSourceFile, SourceId>::get(),
            start: LineAndColumn::invalid(),
            end: LineAndColumn::invalid(),
        }));
        let _current_source_position = rt::guard(current_source_position);
        self.m().default_namespace =
            self.register_declarable::<Namespace>(make_unique_namespace_str(*BASE_NAMESPACE_NAME.p()));
    }
}

impl TargetArchitecture {
    pub unsafe fn construct(&self, force_32bit: bool) {
        self.m().tagged_size = if force_32bit { size_of::<i32>() } else { TAGGED_SIZE as usize };
        self.m().raw_ptr_size = if force_32bit { size_of::<i32>() } else { SYSTEM_POINTER_SIZE as usize };
        self.m().smi_tag_and_shift_size = SMI_TAG_SIZE.wrapping_add(if force_32bit {
            PlatformSmiTagging::SMI_SHIFT_SIZE as i32
        } else {
            SMI_SHIFT_SIZE
        });
        self.m().external_ptr_size = if force_32bit { size_of::<i32>() } else { EXTERNAL_POINTER_SLOT_SIZE as usize };
        self.m().cppheap_ptr_size = if force_32bit { size_of::<i32>() } else { CPP_HEAP_POINTER_SLOT_SIZE as usize };
        self.m().trusted_ptr_size = if force_32bit { size_of::<i32>() } else { TRUSTED_POINTER_SIZE as usize };
    }
}
