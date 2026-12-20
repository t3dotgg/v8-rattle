// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/contextual.h

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::src::torque::ast::Ast;
use crate::src::torque::copies::lib::__optional::optional::optional_VisitResult;
use crate::src::torque::copies::lib::__vector::vector::{vector_SourceId, vector_TorqueMessage};
use crate::src::torque::declarable::{Builtin, Callable, Macro, Namespace, Scope};
use crate::src::torque::global_context::{GlobalContext, GlobalContext_PerFileStreams, TargetArchitecture};
use crate::src::torque::implementation_visitor::{BindingsManager_LocalLabel, BindingsManager_LocalValue};
use crate::src::torque::kythe_data::KytheData;
use crate::src::torque::ls::globals::Logger;
use crate::src::torque::rust_generator::RustBorder;
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::torque_compiler::TorqueCompilerOptions;
use crate::src::torque::torque_parser::BuildFlags;
use crate::src::torque::type_oracle::TypeOracle;

// {ContextualVariable} provides a clean alternative to a global variable.
// The contextual variable is mutable, and supports managing the value of
// a variable in a well-nested fashion via the {Scope} class.
// {ContextualVariable} only stores a pointer to the current value, which
// is stored in a {Scope} object. The most recent value can be retrieved
// via Get(). Because only {Scope} has actual storage, there must be at
// least one active {Scope} (i.e. in a surrounding C++ scope), whenever Get()
// is called.
// Note that contextual variables must only be used from the same thread,
// i.e. {Scope} and Get() have to be in the same thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_BuildFlags_BuildFlags {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_CurrentAst_Ast {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_f770 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_CurrentScope_Scope_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_CurrentSourceFile_SourceId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_e4cb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_DiagnosticsFiles_vector_SourceId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_GlobalContext_GlobalContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_CurrentCallable_Callable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_5d6f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_6175 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_b6f4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_6d75 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_KytheData_KytheData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_e067 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_Logger_Logger {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_RustBorder_RustBorder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_SourceFileMap_SourceFileMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_6eec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_TorqueFileList_vector_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_TorqueMessages_aba8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_TypeOracle_TypeOracle {
    pub _empty: u8,
}

// A {Scope} contains a new object of type {VarType} and gives
// ContextualVariable::Get() access to it. Upon destruction, the contextual
// variable is restored to the state before the {Scope} was created. Scopes
// have to follow a stack discipline:  A {Scope} has to be destructed before
// any older scope is destructed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_BuildFlags_BuildFlags_Scope {
    pub value_: BuildFlags,
    pub previous_: *mut ContextualVariable_BuildFlags_BuildFlags_Scope,
}

impl rt::Destroy for ContextualVariable_BuildFlags_BuildFlags_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_BuildFlags_BuildFlags_Scope) {
        ContextualVariable_BuildFlags_BuildFlags_Scope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_CurrentAst_Ast_Scope {
    pub value_: Ast,
    pub previous_: *mut ContextualVariable_CurrentAst_Ast_Scope,
}

impl rt::Destroy for ContextualVariable_CurrentAst_Ast_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_CurrentAst_Ast_Scope) {
        ContextualVariable_CurrentAst_Ast_Scope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_f770_Scope {
    pub value_: TorqueCompilerOptions,
    pub previous_: *mut ContextualVariable_f770_Scope,
}

impl rt::Destroy for ContextualVariable_f770_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_f770_Scope) { ContextualVariable_f770_Scope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_CurrentScope_Scope_ptr_Scope {
    pub value_: *mut Scope,
    pub previous_: *mut ContextualVariable_CurrentScope_Scope_ptr_Scope,
}

impl rt::Destroy for ContextualVariable_CurrentScope_Scope_ptr_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_CurrentScope_Scope_ptr_Scope) {
        ContextualVariable_CurrentScope_Scope_ptr_Scope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_CurrentSourceFile_SourceId_Scope {
    pub value_: SourceId,
    pub previous_: *mut ContextualVariable_CurrentSourceFile_SourceId_Scope,
}

impl rt::Destroy for ContextualVariable_CurrentSourceFile_SourceId_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_CurrentSourceFile_SourceId_Scope) {
        ContextualVariable_CurrentSourceFile_SourceId_Scope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_e4cb_Scope {
    pub value_: SourcePosition,
    pub previous_: *mut ContextualVariable_e4cb_Scope,
}

impl rt::Destroy for ContextualVariable_e4cb_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_e4cb_Scope) { ContextualVariable_e4cb_Scope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_DiagnosticsFiles_vector_SourceId_Scope {
    pub value_: vector_SourceId,
    pub previous_: *mut ContextualVariable_DiagnosticsFiles_vector_SourceId_Scope,
}

impl rt::Destroy for ContextualVariable_DiagnosticsFiles_vector_SourceId_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_DiagnosticsFiles_vector_SourceId_Scope) {
        ContextualVariable_DiagnosticsFiles_vector_SourceId_Scope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_GlobalContext_GlobalContext_Scope {
    pub value_: GlobalContext,
    pub previous_: *mut ContextualVariable_GlobalContext_GlobalContext_Scope,
}

impl rt::Destroy for ContextualVariable_GlobalContext_GlobalContext_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_GlobalContext_GlobalContext_Scope) {
        ContextualVariable_GlobalContext_GlobalContext_Scope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_CurrentCallable_Callable_ptr_Scope {
    pub value_: *mut Callable,
    pub previous_: *mut ContextualVariable_CurrentCallable_Callable_ptr_Scope,
}

impl rt::Destroy for ContextualVariable_CurrentCallable_Callable_ptr_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_CurrentCallable_Callable_ptr_Scope) {
        ContextualVariable_CurrentCallable_Callable_ptr_Scope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_5d6f_Scope {
    pub value_: *mut GlobalContext_PerFileStreams,
    pub previous_: *mut ContextualVariable_5d6f_Scope,
}

impl rt::Destroy for ContextualVariable_5d6f_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_5d6f_Scope) { ContextualVariable_5d6f_Scope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_6175_Scope {
    pub value_: optional_VisitResult,
    pub previous_: *mut ContextualVariable_6175_Scope,
}

impl rt::Destroy for ContextualVariable_6175_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_6175_Scope) { ContextualVariable_6175_Scope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_b6f4_Scope {
    pub value_: BindingsManager_LocalLabel,
    pub previous_: *mut ContextualVariable_b6f4_Scope,
}

impl rt::Destroy for ContextualVariable_b6f4_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_b6f4_Scope) { ContextualVariable_b6f4_Scope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_6d75_Scope {
    pub value_: BindingsManager_LocalValue,
    pub previous_: *mut ContextualVariable_6d75_Scope,
}

impl rt::Destroy for ContextualVariable_6d75_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_6d75_Scope) { ContextualVariable_6d75_Scope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_KytheData_KytheData_Scope {
    pub value_: KytheData,
    pub previous_: *mut ContextualVariable_KytheData_KytheData_Scope,
}

impl rt::Destroy for ContextualVariable_KytheData_KytheData_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_KytheData_KytheData_Scope) {
        ContextualVariable_KytheData_KytheData_Scope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_e067_Scope {
    pub value_: LanguageServerData,
    pub previous_: *mut ContextualVariable_e067_Scope,
}

impl rt::Destroy for ContextualVariable_e067_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_e067_Scope) { ContextualVariable_e067_Scope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_Logger_Logger_Scope {
    pub value_: Logger,
    pub previous_: *mut ContextualVariable_Logger_Logger_Scope,
}

impl rt::Destroy for ContextualVariable_Logger_Logger_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Logger_Logger_Scope) {
        ContextualVariable_Logger_Logger_Scope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_RustBorder_RustBorder_Scope {
    pub value_: RustBorder,
    pub previous_: *mut ContextualVariable_RustBorder_RustBorder_Scope,
}

impl rt::Destroy for ContextualVariable_RustBorder_RustBorder_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_RustBorder_RustBorder_Scope) {
        ContextualVariable_RustBorder_RustBorder_Scope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_SourceFileMap_SourceFileMap_Scope {
    pub value_: SourceFileMap,
    pub previous_: *mut ContextualVariable_SourceFileMap_SourceFileMap_Scope,
}

impl rt::Destroy for ContextualVariable_SourceFileMap_SourceFileMap_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_SourceFileMap_SourceFileMap_Scope) {
        ContextualVariable_SourceFileMap_SourceFileMap_Scope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_6eec_Scope {
    pub value_: TargetArchitecture,
    pub previous_: *mut ContextualVariable_6eec_Scope,
}

impl rt::Destroy for ContextualVariable_6eec_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_6eec_Scope) { ContextualVariable_6eec_Scope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_TorqueFileList_vector_string_Scope {
    pub value_: vector_string,
    pub previous_: *mut ContextualVariable_TorqueFileList_vector_string_Scope,
}

impl rt::Destroy for ContextualVariable_TorqueFileList_vector_string_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_TorqueFileList_vector_string_Scope) {
        ContextualVariable_TorqueFileList_vector_string_Scope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_TorqueMessages_aba8_Scope {
    pub value_: vector_TorqueMessage,
    pub previous_: *mut ContextualVariable_TorqueMessages_aba8_Scope,
}

impl rt::Destroy for ContextualVariable_TorqueMessages_aba8_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_TorqueMessages_aba8_Scope) {
        ContextualVariable_TorqueMessages_aba8_Scope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_TypeOracle_TypeOracle_Scope {
    pub value_: TypeOracle,
    pub previous_: *mut ContextualVariable_TypeOracle_TypeOracle_Scope,
}

impl rt::Destroy for ContextualVariable_TypeOracle_TypeOracle_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_TypeOracle_TypeOracle_Scope) {
        ContextualVariable_TypeOracle_TypeOracle_Scope::dtor(this)
    }
}

impl ContextualVariable_BuildFlags_BuildFlags_Scope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BuildFlags::ctor(&raw mut (*this).value_);
        (*this).previous_ = *ContextualVariable_BuildFlags_BuildFlags::Top();
        *ContextualVariable_BuildFlags_BuildFlags::Top() = this;
    }
}

impl ContextualVariable_CurrentAst_Ast_Scope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).value_ = rt::zeroed!(Ast);
        Ast::ctor(&raw mut (*this).value_);
        (*this).previous_ = *ContextualVariable_CurrentAst_Ast::Top();
        *ContextualVariable_CurrentAst_Ast::Top() = this;
    }
}

impl ContextualVariable_f770_Scope {
    #[inline]
    pub unsafe fn ctor_TorqueCompilerOptions_ref(this: *mut Self, args: *mut TorqueCompilerOptions) {
        TorqueCompilerOptions::ctor_TorqueCompilerOptions_ref(&raw mut (*this).value_, args);
        (*this).previous_ = *ContextualVariable_f770::Top();
        *ContextualVariable_f770::Top() = this;
    }
}

impl ContextualVariable_CurrentScope_Scope_ptr_Scope {
    #[inline]
    pub unsafe fn ctor_mutrtcvoid(this: *mut Self, args: *mut *mut rt::c_void) {
        (*this).value_ = std::ptr::null_mut::<Scope>();
        (*this).previous_ = *ContextualVariable_CurrentScope_Scope_ptr::Top();
        *ContextualVariable_CurrentScope_Scope_ptr::Top() = this;
    }

    #[inline]
    pub unsafe fn ctor_Builtin_ptr_ref(this: *mut Self, args: *mut Builtin) {
        (*this).value_ = args as *mut Scope;
        (*this).previous_ = *ContextualVariable_CurrentScope_Scope_ptr::Top();
        *ContextualVariable_CurrentScope_Scope_ptr::Top() = this;
    }

    #[inline]
    pub unsafe fn ctor_Callable_ptr_ref(this: *mut Self, args: *mut Callable) {
        (*this).value_ = args as *mut Scope;
        (*this).previous_ = *ContextualVariable_CurrentScope_Scope_ptr::Top();
        *ContextualVariable_CurrentScope_Scope_ptr::Top() = this;
    }

    #[inline]
    pub unsafe fn ctor_Macro_ptr_ref(this: *mut Self, args: *mut Macro) {
        (*this).value_ = args as *mut Scope;
        (*this).previous_ = *ContextualVariable_CurrentScope_Scope_ptr::Top();
        *ContextualVariable_CurrentScope_Scope_ptr::Top() = this;
    }

    #[inline]
    pub unsafe fn ctor_Namespace_ptr_ref(this: *mut Self, args: *mut Namespace) {
        (*this).value_ = args as *mut Scope;
        (*this).previous_ = *ContextualVariable_CurrentScope_Scope_ptr::Top();
        *ContextualVariable_CurrentScope_Scope_ptr::Top() = this;
    }

    #[inline]
    pub unsafe fn ctor_Namespace_ptr(this: *mut Self, args: *mut Namespace) {
        (*this).value_ = args as *mut Scope;
        (*this).previous_ = *ContextualVariable_CurrentScope_Scope_ptr::Top();
        *ContextualVariable_CurrentScope_Scope_ptr::Top() = this;
    }

    #[inline]
    pub unsafe fn ctor_Scope_ptr_ref(this: *mut Self, args: *mut Scope) {
        (*this).value_ = args;
        (*this).previous_ = *ContextualVariable_CurrentScope_Scope_ptr::Top();
        *ContextualVariable_CurrentScope_Scope_ptr::Top() = this;
    }

    #[inline]
    pub unsafe fn ctor_Scope_ptr(this: *mut Self, args: *mut Scope) {
        (*this).value_ = args;
        (*this).previous_ = *ContextualVariable_CurrentScope_Scope_ptr::Top();
        *ContextualVariable_CurrentScope_Scope_ptr::Top() = this;
    }
}

impl ContextualVariable_CurrentSourceFile_SourceId_Scope {
    #[inline]
    pub unsafe fn ctor_SourceId_ref(this: *mut Self, args: SourceId) {
        (*this).value_ = args;
        (*this).previous_ = *ContextualVariable_CurrentSourceFile_SourceId::Top();
        *ContextualVariable_CurrentSourceFile_SourceId::Top() = this;
    }

    #[inline]
    pub unsafe fn ctor_SourceId(this: *mut Self, args: SourceId) {
        (*this).value_ = args;
        (*this).previous_ = *ContextualVariable_CurrentSourceFile_SourceId::Top();
        *ContextualVariable_CurrentSourceFile_SourceId::Top() = this;
    }
}

impl ContextualVariable_e4cb_Scope {
    #[inline]
    pub unsafe fn base_ctor_SourcePosition_ref_SourcePosition_ref_39_4172b(
        this: *mut Self,
        args: *const SourcePosition,
    ) {
        (*this).value_ = *args;
        (*this).previous_ = *ContextualVariable_e4cb::Top();
        *ContextualVariable_e4cb::Top() = this;
    }

    #[inline]
    pub unsafe fn base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(this: *mut Self, args: *mut SourcePosition) {
        (*this).value_ = *args;
        (*this).previous_ = *ContextualVariable_e4cb::Top();
        *ContextualVariable_e4cb::Top() = this;
    }

    #[inline]
    pub unsafe fn ctor_SourcePosition(this: *mut Self, args: *mut SourcePosition) {
        (*this).value_ = *args;
        (*this).previous_ = *ContextualVariable_e4cb::Top();
        *ContextualVariable_e4cb::Top() = this;
    }
}

impl ContextualVariable_DiagnosticsFiles_vector_SourceId_Scope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).value_ = vector_SourceId::new();
        (*this).previous_ = *ContextualVariable_DiagnosticsFiles_vector_SourceId::Top();
        *ContextualVariable_DiagnosticsFiles_vector_SourceId::Top() = this;
    }
}

impl ContextualVariable_GlobalContext_GlobalContext_Scope {
    #[inline]
    pub unsafe fn ctor_Ast(this: *mut Self, args: *mut Ast) {
        {
            rt::temp!(t_1, Ast);
            GlobalContext::ctor(&raw mut (*this).value_, {
                Ast::ctor_Ast_ref(t_1.p(), args);
                t_1.live()
            });
        }
        (*this).previous_ = *ContextualVariable_GlobalContext_GlobalContext::Top();
        *ContextualVariable_GlobalContext_GlobalContext::Top() = this;
    }
}

impl ContextualVariable_CurrentCallable_Callable_ptr_Scope {
    #[inline]
    pub unsafe fn ctor_mutrtcvoid(this: *mut Self, args: *mut *mut rt::c_void) {
        (*this).value_ = std::ptr::null_mut::<Callable>();
        (*this).previous_ = *ContextualVariable_CurrentCallable_Callable_ptr::Top();
        *ContextualVariable_CurrentCallable_Callable_ptr::Top() = this;
    }

    #[inline]
    pub unsafe fn ctor_Builtin_ptr_ref(this: *mut Self, args: *mut Builtin) {
        (*this).value_ = args as *mut Callable;
        (*this).previous_ = *ContextualVariable_CurrentCallable_Callable_ptr::Top();
        *ContextualVariable_CurrentCallable_Callable_ptr::Top() = this;
    }

    #[inline]
    pub unsafe fn ctor_Macro_ptr_ref(this: *mut Self, args: *mut Macro) {
        (*this).value_ = args as *mut Callable;
        (*this).previous_ = *ContextualVariable_CurrentCallable_Callable_ptr::Top();
        *ContextualVariable_CurrentCallable_Callable_ptr::Top() = this;
    }
}

impl ContextualVariable_5d6f_Scope {
    #[inline]
    pub unsafe fn ctor_PerFileStreams_ptr(this: *mut Self, args: *mut GlobalContext_PerFileStreams) {
        (*this).value_ = args;
        (*this).previous_ = *ContextualVariable_5d6f::Top();
        *ContextualVariable_5d6f::Top() = this;
    }
}

impl ContextualVariable_6175_Scope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).value_ = optional_VisitResult::new();
        (*this).previous_ = *ContextualVariable_6175::Top();
        *ContextualVariable_6175::Top() = this;
    }
}

impl ContextualVariable_b6f4_Scope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).value_ = BindingsManager_LocalLabel::new();
        (*this).previous_ = *ContextualVariable_b6f4::Top();
        *ContextualVariable_b6f4::Top() = this;
    }
}

impl ContextualVariable_6d75_Scope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).value_ = BindingsManager_LocalValue::new();
        (*this).previous_ = *ContextualVariable_6d75::Top();
        *ContextualVariable_6d75::Top() = this;
    }
}

impl ContextualVariable_KytheData_KytheData_Scope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).value_ = rt::zeroed!(KytheData);
        KytheData::ctor(&raw mut (*this).value_);
        (*this).previous_ = *ContextualVariable_KytheData_KytheData::Top();
        *ContextualVariable_KytheData_KytheData::Top() = this;
    }
}

impl ContextualVariable_e067_Scope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).value_ = rt::zeroed!(LanguageServerData);
        LanguageServerData::ctor(&raw mut (*this).value_);
        (*this).previous_ = *ContextualVariable_e067::Top();
        *ContextualVariable_e067::Top() = this;
    }
}

impl ContextualVariable_Logger_Logger_Scope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Logger::ctor(&raw mut (*this).value_);
        (*this).previous_ = *ContextualVariable_Logger_Logger::Top();
        *ContextualVariable_Logger_Logger::Top() = this;
    }
}

impl ContextualVariable_RustBorder_RustBorder_Scope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).value_ = rt::zeroed!(RustBorder);
        RustBorder::ctor(&raw mut (*this).value_);
        (*this).previous_ = *ContextualVariable_RustBorder_RustBorder::Top();
        *ContextualVariable_RustBorder_RustBorder::Top() = this;
    }
}

impl ContextualVariable_SourceFileMap_SourceFileMap_Scope {
    #[inline]
    pub unsafe fn ctor_i8_array_ref(this: *mut Self, args: *const [i8; 1]) {
        {
            rt::temp!(t_1, string);
            SourceFileMap::ctor(&raw mut (*this).value_, {
                string::ctor_0(t_1.p(), args as *const i8, rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        (*this).previous_ = *ContextualVariable_SourceFileMap_SourceFileMap::Top();
        *ContextualVariable_SourceFileMap_SourceFileMap::Top() = this;
    }

    #[inline]
    pub unsafe fn ctor_string_ref(this: *mut Self, args: *mut string) {
        {
            rt::temp!(t_1, string);
            SourceFileMap::ctor(&raw mut (*this).value_, {
                string::__Cr_ctor_string_ref_366d5(t_1.p(), args);
                t_1.live()
            });
        }
        (*this).previous_ = *ContextualVariable_SourceFileMap_SourceFileMap::Top();
        *ContextualVariable_SourceFileMap_SourceFileMap::Top() = this;
    }

    #[inline]
    pub unsafe fn ctor_SourceFileMap_ref(this: *mut Self, args: *mut SourceFileMap) {
        SourceFileMap::torque_ctor_SourceFileMap_ref_aadbc(&raw mut (*this).value_, args);
        (*this).previous_ = *ContextualVariable_SourceFileMap_SourceFileMap::Top();
        *ContextualVariable_SourceFileMap_SourceFileMap::Top() = this;
    }
}

impl ContextualVariable_6eec_Scope {
    #[inline]
    pub unsafe fn ctor_bool_ref(this: *mut Self, args: bool) {
        TargetArchitecture::ctor(&raw mut (*this).value_, args);
        (*this).previous_ = *ContextualVariable_6eec::Top();
        *ContextualVariable_6eec::Top() = this;
    }
}

impl ContextualVariable_TorqueFileList_vector_string_Scope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).value_ = vector_string::__Cr_new_47bef();
        (*this).previous_ = *ContextualVariable_TorqueFileList_vector_string::Top();
        *ContextualVariable_TorqueFileList_vector_string::Top() = this;
    }
}

impl ContextualVariable_TorqueMessages_aba8_Scope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).value_ = vector_TorqueMessage::new();
        (*this).previous_ = *ContextualVariable_TorqueMessages_aba8::Top();
        *ContextualVariable_TorqueMessages_aba8::Top() = this;
    }
}

impl ContextualVariable_TypeOracle_TypeOracle_Scope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypeOracle::ctor(&raw mut (*this).value_);
        (*this).previous_ = *ContextualVariable_TypeOracle_TypeOracle::Top();
        *ContextualVariable_TypeOracle_TypeOracle::Top() = this;
    }
}

impl ContextualVariable_BuildFlags_BuildFlags_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *ContextualVariable_BuildFlags_BuildFlags::Top() = (*this).previous_;
        BuildFlags::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_CurrentAst_Ast_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *ContextualVariable_CurrentAst_Ast::Top() = (*this).previous_;
        Ast::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_f770_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *ContextualVariable_f770::Top() = (*this).previous_;
        TorqueCompilerOptions::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_CurrentScope_Scope_ptr_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *ContextualVariable_CurrentScope_Scope_ptr::Top() = (*this).previous_; }
}

impl ContextualVariable_CurrentSourceFile_SourceId_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *ContextualVariable_CurrentSourceFile_SourceId::Top() = (*this).previous_; }
}

impl ContextualVariable_e4cb_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *ContextualVariable_e4cb::Top() = (*this).previous_; }
}

impl ContextualVariable_DiagnosticsFiles_vector_SourceId_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *ContextualVariable_DiagnosticsFiles_vector_SourceId::Top() = (*this).previous_;
        vector_SourceId::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_GlobalContext_GlobalContext_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *ContextualVariable_GlobalContext_GlobalContext::Top() = (*this).previous_;
        GlobalContext::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_CurrentCallable_Callable_ptr_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *ContextualVariable_CurrentCallable_Callable_ptr::Top() = (*this).previous_; }
}

impl ContextualVariable_5d6f_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *ContextualVariable_5d6f::Top() = (*this).previous_; }
}

impl ContextualVariable_6175_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *ContextualVariable_6175::Top() = (*this).previous_;
        optional_VisitResult::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_b6f4_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *ContextualVariable_b6f4::Top() = (*this).previous_;
        BindingsManager_LocalLabel::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_6d75_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *ContextualVariable_6d75::Top() = (*this).previous_;
        BindingsManager_LocalValue::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_KytheData_KytheData_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *ContextualVariable_KytheData_KytheData::Top() = (*this).previous_;
        KytheData::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_e067_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *ContextualVariable_e067::Top() = (*this).previous_;
        LanguageServerData::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_Logger_Logger_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *ContextualVariable_Logger_Logger::Top() = (*this).previous_;
        Logger::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_RustBorder_RustBorder_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *ContextualVariable_RustBorder_RustBorder::Top() = (*this).previous_;
        RustBorder::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_SourceFileMap_SourceFileMap_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *ContextualVariable_SourceFileMap_SourceFileMap::Top() = (*this).previous_;
        SourceFileMap::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_6eec_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *ContextualVariable_6eec::Top() = (*this).previous_; }
}

impl ContextualVariable_TorqueFileList_vector_string_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *ContextualVariable_TorqueFileList_vector_string::Top() = (*this).previous_;
        vector_string::__Cr_dtor_81355(&raw mut (*this).value_);
    }
}

impl ContextualVariable_TorqueMessages_aba8_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *ContextualVariable_TorqueMessages_aba8::Top() = (*this).previous_;
        vector_TorqueMessage::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_TypeOracle_TypeOracle_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *ContextualVariable_TypeOracle_TypeOracle::Top() = (*this).previous_;
        TypeOracle::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_BuildFlags_BuildFlags_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut BuildFlags { &raw mut (*this).value_ }
}

impl ContextualVariable_CurrentAst_Ast_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut Ast { &raw mut (*this).value_ }
}

impl ContextualVariable_CurrentScope_Scope_ptr_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut *mut Scope { &raw mut (*this).value_ }
}

impl ContextualVariable_CurrentSourceFile_SourceId_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut SourceId { &raw mut (*this).value_ }
}

impl ContextualVariable_e4cb_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut SourcePosition { &raw mut (*this).value_ }
}

impl ContextualVariable_DiagnosticsFiles_vector_SourceId_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut vector_SourceId { &raw mut (*this).value_ }
}

impl ContextualVariable_GlobalContext_GlobalContext_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut GlobalContext { &raw mut (*this).value_ }
}

impl ContextualVariable_CurrentCallable_Callable_ptr_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut *mut Callable { &raw mut (*this).value_ }
}

impl ContextualVariable_5d6f_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut *mut GlobalContext_PerFileStreams { &raw mut (*this).value_ }
}

impl ContextualVariable_6175_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut optional_VisitResult { &raw mut (*this).value_ }
}

impl ContextualVariable_b6f4_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut BindingsManager_LocalLabel { &raw mut (*this).value_ }
}

impl ContextualVariable_6d75_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut BindingsManager_LocalValue { &raw mut (*this).value_ }
}

impl ContextualVariable_KytheData_KytheData_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut KytheData { &raw mut (*this).value_ }
}

impl ContextualVariable_e067_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut LanguageServerData { &raw mut (*this).value_ }
}

impl ContextualVariable_Logger_Logger_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut Logger { &raw mut (*this).value_ }
}

impl ContextualVariable_RustBorder_RustBorder_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut RustBorder { &raw mut (*this).value_ }
}

impl ContextualVariable_SourceFileMap_SourceFileMap_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut SourceFileMap { &raw mut (*this).value_ }
}

impl ContextualVariable_6eec_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut TargetArchitecture { &raw mut (*this).value_ }
}

impl ContextualVariable_TorqueFileList_vector_string_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut vector_string { &raw mut (*this).value_ }
}

impl ContextualVariable_TorqueMessages_aba8_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut vector_TorqueMessage { &raw mut (*this).value_ }
}

impl ContextualVariable_TypeOracle_TypeOracle_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut TypeOracle { &raw mut (*this).value_ }
}

impl ContextualVariable_BuildFlags_BuildFlags {
    #[inline]
    pub unsafe fn Get() -> *mut BuildFlags { ContextualVariable_BuildFlags_BuildFlags_Scope::Value(*Self::Top()) }
}

impl ContextualVariable_CurrentAst_Ast {
    #[inline]
    pub unsafe fn Get() -> *mut Ast { ContextualVariable_CurrentAst_Ast_Scope::Value(*Self::Top()) }
}

impl ContextualVariable_CurrentScope_Scope_ptr {
    #[inline]
    pub unsafe fn Get() -> *mut *mut Scope { ContextualVariable_CurrentScope_Scope_ptr_Scope::Value(*Self::Top()) }
}

impl ContextualVariable_CurrentSourceFile_SourceId {
    #[inline]
    pub unsafe fn Get() -> *mut SourceId { ContextualVariable_CurrentSourceFile_SourceId_Scope::Value(*Self::Top()) }
}

impl ContextualVariable_e4cb {
    #[inline]
    pub unsafe fn Get() -> *mut SourcePosition { ContextualVariable_e4cb_Scope::Value(*Self::Top()) }
}

impl ContextualVariable_DiagnosticsFiles_vector_SourceId {
    #[inline]
    pub unsafe fn Get() -> *mut vector_SourceId {
        ContextualVariable_DiagnosticsFiles_vector_SourceId_Scope::Value(*Self::Top())
    }
}

impl ContextualVariable_GlobalContext_GlobalContext {
    #[inline]
    pub unsafe fn Get() -> *mut GlobalContext {
        ContextualVariable_GlobalContext_GlobalContext_Scope::Value(*Self::Top())
    }
}

impl ContextualVariable_CurrentCallable_Callable_ptr {
    #[inline]
    pub unsafe fn Get() -> *mut *mut Callable {
        ContextualVariable_CurrentCallable_Callable_ptr_Scope::Value(*Self::Top())
    }
}

impl ContextualVariable_5d6f {
    #[inline]
    pub unsafe fn Get() -> *mut *mut GlobalContext_PerFileStreams { ContextualVariable_5d6f_Scope::Value(*Self::Top()) }
}

impl ContextualVariable_6175 {
    #[inline]
    pub unsafe fn Get() -> *mut optional_VisitResult { ContextualVariable_6175_Scope::Value(*Self::Top()) }
}

impl ContextualVariable_b6f4 {
    #[inline]
    pub unsafe fn Get() -> *mut BindingsManager_LocalLabel { ContextualVariable_b6f4_Scope::Value(*Self::Top()) }
}

impl ContextualVariable_6d75 {
    #[inline]
    pub unsafe fn Get() -> *mut BindingsManager_LocalValue { ContextualVariable_6d75_Scope::Value(*Self::Top()) }
}

impl ContextualVariable_KytheData_KytheData {
    #[inline]
    pub unsafe fn Get() -> *mut KytheData { ContextualVariable_KytheData_KytheData_Scope::Value(*Self::Top()) }
}

impl ContextualVariable_e067 {
    #[inline]
    pub unsafe fn Get() -> *mut LanguageServerData { ContextualVariable_e067_Scope::Value(*Self::Top()) }
}

impl ContextualVariable_Logger_Logger {
    #[inline]
    pub unsafe fn Get() -> *mut Logger { ContextualVariable_Logger_Logger_Scope::Value(*Self::Top()) }
}

impl ContextualVariable_RustBorder_RustBorder {
    #[inline]
    pub unsafe fn Get() -> *mut RustBorder { ContextualVariable_RustBorder_RustBorder_Scope::Value(*Self::Top()) }
}

impl ContextualVariable_SourceFileMap_SourceFileMap {
    #[inline]
    pub unsafe fn Get() -> *mut SourceFileMap {
        ContextualVariable_SourceFileMap_SourceFileMap_Scope::Value(*Self::Top())
    }
}

impl ContextualVariable_6eec {
    #[inline]
    pub unsafe fn Get() -> *mut TargetArchitecture { ContextualVariable_6eec_Scope::Value(*Self::Top()) }
}

impl ContextualVariable_TorqueFileList_vector_string {
    #[inline]
    pub unsafe fn Get() -> *mut vector_string {
        ContextualVariable_TorqueFileList_vector_string_Scope::Value(*Self::Top())
    }
}

impl ContextualVariable_TorqueMessages_aba8 {
    #[inline]
    pub unsafe fn Get() -> *mut vector_TorqueMessage {
        ContextualVariable_TorqueMessages_aba8_Scope::Value(*Self::Top())
    }
}

impl ContextualVariable_TypeOracle_TypeOracle {
    #[inline]
    pub unsafe fn Get() -> *mut TypeOracle { ContextualVariable_TypeOracle_TypeOracle_Scope::Value(*Self::Top()) }
}

impl ContextualVariable_CurrentScope_Scope_ptr {
    #[inline]
    pub unsafe fn HasScope() -> bool { !(*Self::Top()).is_null() }
}

impl ContextualVariable_e4cb {
    #[inline]
    pub unsafe fn HasScope() -> bool { !(*Self::Top()).is_null() }
}

impl ContextualVariable_5d6f {
    #[inline]
    pub unsafe fn HasScope() -> bool { !(*Self::Top()).is_null() }
}

rt::thread_local! { pub static ContextualVariable_BuildFlags_BuildFlags_top_: *mut ContextualVariable_BuildFlags_BuildFlags_Scope; }

rt::thread_local! { pub static ContextualVariable_CurrentAst_Ast_top_: *mut ContextualVariable_CurrentAst_Ast_Scope; }

rt::thread_local! { pub static ContextualVariable_f770_top_: *mut ContextualVariable_f770_Scope; }

rt::thread_local! { pub static ContextualVariable_CurrentScope_Scope_ptr_top_: *mut ContextualVariable_CurrentScope_Scope_ptr_Scope; }

rt::thread_local! { pub static ContextualVariable_CurrentSourceFile_SourceId_top_: *mut ContextualVariable_CurrentSourceFile_SourceId_Scope; }

rt::thread_local! { pub static ContextualVariable_e4cb_top_: *mut ContextualVariable_e4cb_Scope; }

rt::thread_local! { pub static ContextualVariable_DiagnosticsFiles_vector_SourceId_top_: *mut ContextualVariable_DiagnosticsFiles_vector_SourceId_Scope; }

rt::thread_local! { pub static ContextualVariable_GlobalContext_GlobalContext_top_: *mut ContextualVariable_GlobalContext_GlobalContext_Scope; }

rt::thread_local! { pub static ContextualVariable_CurrentCallable_Callable_ptr_top_: *mut ContextualVariable_CurrentCallable_Callable_ptr_Scope; }

rt::thread_local! { pub static ContextualVariable_5d6f_top_: *mut ContextualVariable_5d6f_Scope; }

rt::thread_local! { pub static ContextualVariable_6175_top_: *mut ContextualVariable_6175_Scope; }

rt::thread_local! { pub static ContextualVariable_b6f4_top_: *mut ContextualVariable_b6f4_Scope; }

rt::thread_local! { pub static ContextualVariable_6d75_top_: *mut ContextualVariable_6d75_Scope; }

rt::thread_local! { pub static ContextualVariable_KytheData_KytheData_top_: *mut ContextualVariable_KytheData_KytheData_Scope; }

rt::thread_local! { pub static ContextualVariable_e067_top_: *mut ContextualVariable_e067_Scope; }

rt::thread_local! { pub static ContextualVariable_Logger_Logger_top_: *mut ContextualVariable_Logger_Logger_Scope; }

rt::thread_local! { pub static ContextualVariable_RustBorder_RustBorder_top_: *mut ContextualVariable_RustBorder_RustBorder_Scope; }

rt::thread_local! { pub static ContextualVariable_SourceFileMap_SourceFileMap_top_: *mut ContextualVariable_SourceFileMap_SourceFileMap_Scope; }

rt::thread_local! { pub static ContextualVariable_6eec_top_: *mut ContextualVariable_6eec_Scope; }

rt::thread_local! { pub static ContextualVariable_TorqueFileList_vector_string_top_: *mut ContextualVariable_TorqueFileList_vector_string_Scope; }

rt::thread_local! { pub static ContextualVariable_TorqueMessages_aba8_top_: *mut ContextualVariable_TorqueMessages_aba8_Scope; }

rt::thread_local! { pub static ContextualVariable_TypeOracle_TypeOracle_top_: *mut ContextualVariable_TypeOracle_TypeOracle_Scope; }

impl ContextualVariable_BuildFlags_BuildFlags {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_BuildFlags_BuildFlags_Scope {
        ContextualVariable_BuildFlags_BuildFlags_top_.p()
    }
}

impl ContextualVariable_CurrentAst_Ast {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_CurrentAst_Ast_Scope {
        ContextualVariable_CurrentAst_Ast_top_.p()
    }
}

impl ContextualVariable_f770 {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_f770_Scope { ContextualVariable_f770_top_.p() }
}

impl ContextualVariable_CurrentScope_Scope_ptr {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_CurrentScope_Scope_ptr_Scope {
        ContextualVariable_CurrentScope_Scope_ptr_top_.p()
    }
}

impl ContextualVariable_CurrentSourceFile_SourceId {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_CurrentSourceFile_SourceId_Scope {
        ContextualVariable_CurrentSourceFile_SourceId_top_.p()
    }
}

impl ContextualVariable_e4cb {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_e4cb_Scope { ContextualVariable_e4cb_top_.p() }
}

impl ContextualVariable_DiagnosticsFiles_vector_SourceId {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_DiagnosticsFiles_vector_SourceId_Scope {
        ContextualVariable_DiagnosticsFiles_vector_SourceId_top_.p()
    }
}

impl ContextualVariable_GlobalContext_GlobalContext {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_GlobalContext_GlobalContext_Scope {
        ContextualVariable_GlobalContext_GlobalContext_top_.p()
    }
}

impl ContextualVariable_CurrentCallable_Callable_ptr {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_CurrentCallable_Callable_ptr_Scope {
        ContextualVariable_CurrentCallable_Callable_ptr_top_.p()
    }
}

impl ContextualVariable_5d6f {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_5d6f_Scope { ContextualVariable_5d6f_top_.p() }
}

impl ContextualVariable_6175 {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_6175_Scope { ContextualVariable_6175_top_.p() }
}

impl ContextualVariable_b6f4 {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_b6f4_Scope { ContextualVariable_b6f4_top_.p() }
}

impl ContextualVariable_6d75 {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_6d75_Scope { ContextualVariable_6d75_top_.p() }
}

impl ContextualVariable_KytheData_KytheData {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_KytheData_KytheData_Scope {
        ContextualVariable_KytheData_KytheData_top_.p()
    }
}

impl ContextualVariable_e067 {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_e067_Scope { ContextualVariable_e067_top_.p() }
}

impl ContextualVariable_Logger_Logger {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_Logger_Logger_Scope {
        ContextualVariable_Logger_Logger_top_.p()
    }
}

impl ContextualVariable_RustBorder_RustBorder {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_RustBorder_RustBorder_Scope {
        ContextualVariable_RustBorder_RustBorder_top_.p()
    }
}

impl ContextualVariable_SourceFileMap_SourceFileMap {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_SourceFileMap_SourceFileMap_Scope {
        ContextualVariable_SourceFileMap_SourceFileMap_top_.p()
    }
}

impl ContextualVariable_6eec {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_6eec_Scope { ContextualVariable_6eec_top_.p() }
}

impl ContextualVariable_TorqueFileList_vector_string {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_TorqueFileList_vector_string_Scope {
        ContextualVariable_TorqueFileList_vector_string_top_.p()
    }
}

impl ContextualVariable_TorqueMessages_aba8 {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_TorqueMessages_aba8_Scope {
        ContextualVariable_TorqueMessages_aba8_top_.p()
    }
}

impl ContextualVariable_TypeOracle_TypeOracle {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_TypeOracle_TypeOracle_Scope {
        ContextualVariable_TypeOracle_TypeOracle_top_.p()
    }
}
