// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/contextual.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_VisitResult_0};
use crate::lib::__vector::vector::{vector_SourceId, vector_TorqueMessage, vector_string};
use crate::lib::string::basic_string;
use crate::src::base::contextual::{
    ContextualVariable, ContextualVariable_6175, ContextualVariable_6175_Scope, ContextualVariable_6d75,
    ContextualVariable_6d75_Scope, ContextualVariable_Scope, ContextualVariable_b6f4, ContextualVariable_b6f4_Scope,
};
use crate::src::torque::ast::{Ast, CurrentAst};
use crate::src::torque::declarable::{Callable, CurrentScope, Scope};
use crate::src::torque::global_context::{GlobalContext, GlobalContext_PerFileStreams, TargetArchitecture};
use crate::src::torque::implementation_visitor::{
    BindingsManager, ImplementationVisitor_CurrentCallable, ImplementationVisitor_CurrentFileStreams, LocalLabel,
    LocalValue,
};
use crate::src::torque::kythe_data::KytheData;
use crate::src::torque::ls::globals::{Logger, TorqueFileList};
use crate::src::torque::ls::message_handler::DiagnosticsFiles;
use crate::src::torque::rust_generator::RustBorder;
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{
    CurrentSourceFile, CurrentSourcePosition, SourceFileMap, SourceId, SourcePosition,
};
use crate::src::torque::torque_compiler::{CurrentCompilerOptions, TorqueCompilerOptions};
use crate::src::torque::torque_parser::BuildFlags;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::VisitResult;
use crate::src::torque::utils::TorqueMessages;

/// A {Scope} contains a new object of type {VarType} and gives
/// ContextualVariable::Get() access to it. Upon destruction, the contextual
/// variable is restored to the state before the {Scope} was created. Scopes
/// have to follow a stack discipline:  A {Scope} has to be destructed before
/// any older scope is destructed.
impl rt::Destroy for ContextualVariable_Scope<BuildFlags, BuildFlags> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<BuildFlags, BuildFlags>) {
        ContextualVariable_Scope::<BuildFlags, BuildFlags>::base_dtor_be4e1(this)
    }
}

impl rt::Destroy for ContextualVariable_Scope<CurrentAst, Ast> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<CurrentAst, Ast>) {
        ContextualVariable_Scope::<CurrentAst, Ast>::base_dtor_e9b86(this)
    }
}

impl rt::Destroy for ContextualVariable_Scope<CurrentCompilerOptions, TorqueCompilerOptions> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<CurrentCompilerOptions, TorqueCompilerOptions>) {
        ContextualVariable_Scope::<CurrentCompilerOptions, TorqueCompilerOptions>::base_dtor_470df(this)
    }
}

impl rt::Destroy for ContextualVariable_Scope<CurrentScope, *mut Scope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<CurrentScope, *mut Scope>) {
        ContextualVariable_Scope::<CurrentScope, *mut Scope>::base_dtor_1110e(this)
    }
}

impl rt::Destroy for ContextualVariable_Scope<CurrentSourceFile, SourceId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<CurrentSourceFile, SourceId>) {
        ContextualVariable_Scope::<CurrentSourceFile, SourceId>::base_dtor_3d5aa(this)
    }
}

impl rt::Destroy for ContextualVariable_Scope<CurrentSourcePosition, SourcePosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>) {
        ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::base_dtor_d8e2d(this)
    }
}

impl rt::Destroy for ContextualVariable_Scope<DiagnosticsFiles, vector_SourceId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<DiagnosticsFiles, vector_SourceId>) {
        ContextualVariable_Scope::<DiagnosticsFiles, vector_SourceId>::base_dtor_dedef(this)
    }
}

impl rt::Destroy for ContextualVariable_Scope<GlobalContext, GlobalContext> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<GlobalContext, GlobalContext>) {
        ContextualVariable_Scope::<GlobalContext, GlobalContext>::base_dtor_9fa0d(this)
    }
}

impl rt::Destroy for ContextualVariable_Scope<ImplementationVisitor_CurrentCallable, *mut Callable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<ImplementationVisitor_CurrentCallable, *mut Callable>) {
        ContextualVariable_Scope::<ImplementationVisitor_CurrentCallable, *mut Callable>::base_dtor_07df6(this)
    }
}

impl rt::Destroy
    for ContextualVariable_Scope<ImplementationVisitor_CurrentFileStreams, *mut GlobalContext_PerFileStreams>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut ContextualVariable_Scope<
            ImplementationVisitor_CurrentFileStreams,
            *mut GlobalContext_PerFileStreams,
        >,
    ) {
        ContextualVariable_Scope::<ImplementationVisitor_CurrentFileStreams, *mut GlobalContext_PerFileStreams>::base_dtor_2b59f(this)
    }
}

impl rt::Destroy for ContextualVariable_6175_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_6175_Scope) { ContextualVariable_6175_Scope::base_dtor_08255(this) }
}

impl rt::Destroy for ContextualVariable_b6f4_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_b6f4_Scope) { ContextualVariable_b6f4_Scope::base_dtor_9aa7f(this) }
}

impl rt::Destroy for ContextualVariable_6d75_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_6d75_Scope) { ContextualVariable_6d75_Scope::base_dtor_5ce55(this) }
}

impl rt::Destroy for ContextualVariable_Scope<KytheData, KytheData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<KytheData, KytheData>) {
        ContextualVariable_Scope::<KytheData, KytheData>::base_dtor_fdf23(this)
    }
}

impl rt::Destroy for ContextualVariable_Scope<LanguageServerData, LanguageServerData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<LanguageServerData, LanguageServerData>) {
        ContextualVariable_Scope::<LanguageServerData, LanguageServerData>::base_dtor_d45c8(this)
    }
}

impl rt::Destroy for ContextualVariable_Scope<Logger, Logger> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<Logger, Logger>) {
        ContextualVariable_Scope::<Logger, Logger>::base_dtor_bb9cf(this)
    }
}

impl rt::Destroy for ContextualVariable_Scope<RustBorder, RustBorder> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<RustBorder, RustBorder>) {
        ContextualVariable_Scope::<RustBorder, RustBorder>::base_dtor_88400(this)
    }
}

impl rt::Destroy for ContextualVariable_Scope<SourceFileMap, SourceFileMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<SourceFileMap, SourceFileMap>) {
        ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::base_dtor_c490f(this)
    }
}

impl rt::Destroy for ContextualVariable_Scope<TargetArchitecture, TargetArchitecture> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<TargetArchitecture, TargetArchitecture>) {
        ContextualVariable_Scope::<TargetArchitecture, TargetArchitecture>::base_dtor_38681(this)
    }
}

impl rt::Destroy for ContextualVariable_Scope<TorqueFileList, vector_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<TorqueFileList, vector_string>) {
        ContextualVariable_Scope::<TorqueFileList, vector_string>::base_dtor_7abf2(this)
    }
}

impl rt::Destroy for ContextualVariable_Scope<TorqueMessages, vector_TorqueMessage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<TorqueMessages, vector_TorqueMessage>) {
        ContextualVariable_Scope::<TorqueMessages, vector_TorqueMessage>::base_dtor_24e14(this)
    }
}

impl rt::Destroy for ContextualVariable_Scope<TypeOracle, TypeOracle> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<TypeOracle, TypeOracle>) {
        ContextualVariable_Scope::<TypeOracle, TypeOracle>::base_dtor_a65ff(this)
    }
}

impl ContextualVariable_Scope<BuildFlags, BuildFlags> {
    #[inline]
    pub unsafe fn base_ctor_39_fa9cd(this: *mut Self) {
        BuildFlags::ctor(&raw mut (*this).value_);

        (*this).previous_ = *ContextualVariable::<BuildFlags, BuildFlags>::base_Top_01ed8();
        *ContextualVariable::<BuildFlags, BuildFlags>::base_Top_01ed8() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_be4e1(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<BuildFlags, BuildFlags>::base_Top_01ed8() = (*this).previous_;
        BuildFlags::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_Scope<CurrentAst, Ast> {
    #[inline]
    pub unsafe fn base_ctor_39_72c5d(this: *mut Self) {
        (*this).value_ = rt::zeroed!(Ast);
        Ast::ctor(&raw mut (*this).value_);

        (*this).previous_ = *ContextualVariable::<CurrentAst, Ast>::base_Top_43c9d();
        *ContextualVariable::<CurrentAst, Ast>::base_Top_43c9d() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_e9b86(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<CurrentAst, Ast>::base_Top_43c9d() = (*this).previous_;
        Ast::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_Scope<CurrentCompilerOptions, TorqueCompilerOptions> {
    #[inline]
    pub unsafe fn ctor_TorqueCompilerOptions_ref(this: *mut Self, args: *mut TorqueCompilerOptions) {
        TorqueCompilerOptions::ctor_TorqueCompilerOptions_ref(&raw mut (*this).value_, args);

        (*this).previous_ = *ContextualVariable::<CurrentCompilerOptions, TorqueCompilerOptions>::base_Top_89b8a();
        *ContextualVariable::<CurrentCompilerOptions, TorqueCompilerOptions>::base_Top_89b8a() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_470df(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<CurrentCompilerOptions, TorqueCompilerOptions>::base_Top_89b8a() = (*this).previous_;
        TorqueCompilerOptions::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_Scope<CurrentScope, *mut Scope> {
    #[inline]
    pub unsafe fn base_ctor_mutrtcvoid_mutrtcvoid_ref_39_baeb6(this: *mut Self, args: *mut *mut rt::c_void) {
        (*this).value_ = std::ptr::null_mut::<Scope>();
        (*this).previous_ = *ContextualVariable::<CurrentScope, *mut Scope>::base_Top_b924e();
        *ContextualVariable::<CurrentScope, *mut Scope>::base_Top_b924e() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_1110e(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<CurrentScope, *mut Scope>::base_Top_b924e() = (*this).previous_;
    }
}

impl ContextualVariable_Scope<CurrentSourcePosition, SourcePosition> {
    #[inline]
    pub unsafe fn ctor_SourcePosition_ref_SourcePosition_ref_39(this: *mut Self, args: *const SourcePosition) {
        (*this).value_ = *args;
        (*this).previous_ = *ContextualVariable::<CurrentSourcePosition, SourcePosition>::base_Top_72479();
        *ContextualVariable::<CurrentSourcePosition, SourcePosition>::base_Top_72479() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_d8e2d(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<CurrentSourcePosition, SourcePosition>::base_Top_72479() = (*this).previous_;
    }
}

impl ContextualVariable_Scope<DiagnosticsFiles, vector_SourceId> {
    #[inline]
    pub unsafe fn base_ctor_39_a7155(this: *mut Self) {
        (*this).value_ = vector_SourceId::new();

        (*this).previous_ = *ContextualVariable::<DiagnosticsFiles, vector_SourceId>::base_Top_f9e22();
        *ContextualVariable::<DiagnosticsFiles, vector_SourceId>::base_Top_f9e22() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_dedef(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<DiagnosticsFiles, vector_SourceId>::base_Top_f9e22() = (*this).previous_;
        vector_SourceId::__Cr_dtor_29b11(&raw mut (*this).value_);
    }
}

impl ContextualVariable_Scope<GlobalContext, GlobalContext> {
    #[inline]
    pub unsafe fn ctor_Ast(this: *mut Self, args: *mut Ast) {
        {
            rt::temp!(t_1, Ast);
            GlobalContext::ctor(&raw mut (*this).value_, {
                Ast::ctor_Ast_ref(t_1.p(), args);
                t_1.live()
            });
        }

        (*this).previous_ = *ContextualVariable::<GlobalContext, GlobalContext>::base_Top_5069e();
        *ContextualVariable::<GlobalContext, GlobalContext>::base_Top_5069e() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_9fa0d(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<GlobalContext, GlobalContext>::base_Top_5069e() = (*this).previous_;
        GlobalContext::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_Scope<ImplementationVisitor_CurrentCallable, *mut Callable> {
    #[inline]
    pub unsafe fn base_ctor_mutrtcvoid_mutrtcvoid_ref_39_38145(this: *mut Self, args: *mut *mut rt::c_void) {
        (*this).value_ = std::ptr::null_mut::<Callable>();
        (*this).previous_ =
            *ContextualVariable::<ImplementationVisitor_CurrentCallable, *mut Callable>::base_Top_9d480();
        *ContextualVariable::<ImplementationVisitor_CurrentCallable, *mut Callable>::base_Top_9d480() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_07df6(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<ImplementationVisitor_CurrentCallable, *mut Callable>::base_Top_9d480() =
            (*this).previous_;
    }
}

impl ContextualVariable_Scope<ImplementationVisitor_CurrentFileStreams, *mut GlobalContext_PerFileStreams> {
    #[inline]
    pub unsafe fn ctor_PerFileStreams_ptr(this: *mut Self, args: *mut GlobalContext_PerFileStreams) {
        (*this).value_ = args;
        (*this).previous_ = *ContextualVariable::<
            ImplementationVisitor_CurrentFileStreams,
            *mut GlobalContext_PerFileStreams,
        >::base_Top_2d94b();
        *ContextualVariable::<ImplementationVisitor_CurrentFileStreams, *mut GlobalContext_PerFileStreams>::base_Top_2d94b() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_2b59f(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<ImplementationVisitor_CurrentFileStreams, *mut GlobalContext_PerFileStreams>::base_Top_2d94b() = (*this).previous_;
    }
}

impl ContextualVariable_6175_Scope {
    #[inline]
    pub unsafe fn base_ctor_39_7c51d(this: *mut Self) {
        (*this).value_ = __Cr_optional_695cf::<VisitResult, __optional_move_base_VisitResult_0>::__Cr_new_5e35f();

        (*this).previous_ = *ContextualVariable_6175::base_Top_a96da();
        *ContextualVariable_6175::base_Top_a96da() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_08255(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable_6175::base_Top_a96da() = (*this).previous_;
        __Cr_optional_695cf::<VisitResult, __optional_move_base_VisitResult_0>::__Cr_dtor_61dea(
            &raw mut (*this).value_,
        );
    }
}

impl ContextualVariable_b6f4_Scope {
    #[inline]
    pub unsafe fn base_ctor_39_8a7a3(this: *mut Self) {
        (*this).value_ = BindingsManager::<LocalLabel>::new();

        (*this).previous_ = *ContextualVariable_b6f4::base_Top_5ea30();
        *ContextualVariable_b6f4::base_Top_5ea30() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_9aa7f(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable_b6f4::base_Top_5ea30() = (*this).previous_;
        BindingsManager::<LocalLabel>::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_6d75_Scope {
    #[inline]
    pub unsafe fn base_ctor_39_bdc90(this: *mut Self) {
        (*this).value_ = BindingsManager::<LocalValue>::new();

        (*this).previous_ = *ContextualVariable_6d75::base_Top_39e3d();
        *ContextualVariable_6d75::base_Top_39e3d() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_5ce55(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable_6d75::base_Top_39e3d() = (*this).previous_;
        BindingsManager::<LocalValue>::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_Scope<KytheData, KytheData> {
    #[inline]
    pub unsafe fn base_ctor_39_aa02d(this: *mut Self) {
        (*this).value_ = rt::zeroed!(KytheData);
        KytheData::ctor(&raw mut (*this).value_);

        (*this).previous_ = *ContextualVariable::<KytheData, KytheData>::base_Top_578f9();
        *ContextualVariable::<KytheData, KytheData>::base_Top_578f9() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_fdf23(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<KytheData, KytheData>::base_Top_578f9() = (*this).previous_;
        KytheData::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_Scope<LanguageServerData, LanguageServerData> {
    #[inline]
    pub unsafe fn base_ctor_39_f6370(this: *mut Self) {
        (*this).value_ = rt::zeroed!(LanguageServerData);
        LanguageServerData::ctor(&raw mut (*this).value_);

        (*this).previous_ = *ContextualVariable::<LanguageServerData, LanguageServerData>::base_Top_aeede();
        *ContextualVariable::<LanguageServerData, LanguageServerData>::base_Top_aeede() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_d45c8(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<LanguageServerData, LanguageServerData>::base_Top_aeede() = (*this).previous_;
        LanguageServerData::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_Scope<Logger, Logger> {
    #[inline]
    pub unsafe fn base_ctor_39_7217f(this: *mut Self) {
        Logger::ctor(&raw mut (*this).value_);

        (*this).previous_ = *ContextualVariable::<Logger, Logger>::base_Top_a4b67();
        *ContextualVariable::<Logger, Logger>::base_Top_a4b67() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_bb9cf(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<Logger, Logger>::base_Top_a4b67() = (*this).previous_;
        Logger::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_Scope<RustBorder, RustBorder> {
    #[inline]
    pub unsafe fn base_ctor_39_a8353(this: *mut Self) {
        (*this).value_ = rt::zeroed!(RustBorder);
        RustBorder::ctor(&raw mut (*this).value_);

        (*this).previous_ = *ContextualVariable::<RustBorder, RustBorder>::base_Top_e9651();
        *ContextualVariable::<RustBorder, RustBorder>::base_Top_e9651() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_88400(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<RustBorder, RustBorder>::base_Top_e9651() = (*this).previous_;
        RustBorder::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_Scope<SourceFileMap, SourceFileMap> {
    #[inline]
    pub unsafe fn ctor_i8_array_ref(this: *mut Self, args: *const [i8; 1]) {
        {
            rt::temp!(t_1, basic_string<i8>);
            SourceFileMap::ctor(&raw mut (*this).value_, {
                <basic_string<i8>>::ctor_0(t_1.p(), args as *const i8, rt::zeroed!(allocator<i8>));
                t_1.live()
            });
        }

        (*this).previous_ = *ContextualVariable::<SourceFileMap, SourceFileMap>::base_Top_702bd();
        *ContextualVariable::<SourceFileMap, SourceFileMap>::base_Top_702bd() = this;
    }

    #[inline]
    pub unsafe fn ctor_string_ref(this: *mut Self, args: *mut basic_string<i8>) {
        {
            rt::temp!(t_1, basic_string<i8>);
            SourceFileMap::ctor(&raw mut (*this).value_, {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), args);
                t_1.live()
            });
        }

        (*this).previous_ = *ContextualVariable::<SourceFileMap, SourceFileMap>::base_Top_702bd();
        *ContextualVariable::<SourceFileMap, SourceFileMap>::base_Top_702bd() = this;
    }

    #[inline]
    pub unsafe fn ctor_SourceFileMap_ref(this: *mut Self, args: *mut SourceFileMap) {
        SourceFileMap::torque_ctor_SourceFileMap_ref_aadbc(&raw mut (*this).value_, args);

        (*this).previous_ = *ContextualVariable::<SourceFileMap, SourceFileMap>::base_Top_702bd();
        *ContextualVariable::<SourceFileMap, SourceFileMap>::base_Top_702bd() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_c490f(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<SourceFileMap, SourceFileMap>::base_Top_702bd() = (*this).previous_;
        SourceFileMap::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_Scope<TargetArchitecture, TargetArchitecture> {
    #[inline]
    pub unsafe fn ctor_bool_ref(this: *mut Self, args: bool) {
        TargetArchitecture::ctor(&raw mut (*this).value_, args);
        (*this).previous_ = *ContextualVariable::<TargetArchitecture, TargetArchitecture>::base_Top_02618();
        *ContextualVariable::<TargetArchitecture, TargetArchitecture>::base_Top_02618() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_38681(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<TargetArchitecture, TargetArchitecture>::base_Top_02618() = (*this).previous_;
    }
}

impl ContextualVariable_Scope<TorqueFileList, vector_string> {
    #[inline]
    pub unsafe fn base_ctor_39_5b4ca(this: *mut Self) {
        (*this).value_ = vector_string::new();

        (*this).previous_ = *ContextualVariable::<TorqueFileList, vector_string>::base_Top_64cf7();
        *ContextualVariable::<TorqueFileList, vector_string>::base_Top_64cf7() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_7abf2(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<TorqueFileList, vector_string>::base_Top_64cf7() = (*this).previous_;
        vector_string::__Cr_dtor_81355(&raw mut (*this).value_);
    }
}

impl ContextualVariable_Scope<TorqueMessages, vector_TorqueMessage> {
    #[inline]
    pub unsafe fn base_ctor_39_7a2ca(this: *mut Self) {
        (*this).value_ = vector_TorqueMessage::new();

        (*this).previous_ = *ContextualVariable::<TorqueMessages, vector_TorqueMessage>::base_Top_4ebf5();
        *ContextualVariable::<TorqueMessages, vector_TorqueMessage>::base_Top_4ebf5() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_24e14(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<TorqueMessages, vector_TorqueMessage>::base_Top_4ebf5() = (*this).previous_;
        vector_TorqueMessage::__Cr_dtor_1d9fc(&raw mut (*this).value_);
    }
}

impl ContextualVariable_Scope<TypeOracle, TypeOracle> {
    #[inline]
    pub unsafe fn base_ctor_39_00433(this: *mut Self) {
        TypeOracle::ctor(&raw mut (*this).value_);

        (*this).previous_ = *ContextualVariable::<TypeOracle, TypeOracle>::base_Top_c3e2d();
        *ContextualVariable::<TypeOracle, TypeOracle>::base_Top_c3e2d() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_a65ff(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<TypeOracle, TypeOracle>::base_Top_c3e2d() = (*this).previous_;
        TypeOracle::dtor(&raw mut (*this).value_);
    }
}

impl ContextualVariable_Scope<CurrentSourceFile, SourceId> {
    #[inline]
    pub unsafe fn base_dtor_3d5aa(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<CurrentSourceFile, SourceId>::base_Top_b37e2() = (*this).previous_;
    }
}

impl ContextualVariable<BuildFlags, BuildFlags> {
    #[inline]
    pub unsafe fn base_Get_227fb() -> *mut BuildFlags {
        ContextualVariable_Scope::<BuildFlags, BuildFlags>::Value(*Self::base_Top_01ed8())
    }

    #[inline]
    pub unsafe fn base_Top_01ed8() -> *mut *mut ContextualVariable_Scope<BuildFlags, BuildFlags> {
        ContextualVariable_BuildFlags_BuildFlags_top_.p()
    }
}

impl ContextualVariable<CurrentAst, Ast> {
    #[inline]
    pub unsafe fn base_Get_55196() -> *mut Ast {
        ContextualVariable_Scope::<CurrentAst, Ast>::Value(*Self::base_Top_43c9d())
    }

    #[inline]
    pub unsafe fn base_Top_43c9d() -> *mut *mut ContextualVariable_Scope<CurrentAst, Ast> {
        ContextualVariable_CurrentAst_Ast_top_.p()
    }
}

impl ContextualVariable<CurrentScope, *mut Scope> {
    #[inline]
    pub unsafe fn base_Get_20bd7() -> *mut *mut Scope {
        ContextualVariable_Scope::<CurrentScope, *mut Scope>::Value(*Self::base_Top_b924e())
    }

    #[inline]
    pub unsafe fn base_HasScope_14c5a() -> bool { !(*Self::base_Top_b924e()).is_null() }

    #[inline]
    pub unsafe fn base_Top_b924e() -> *mut *mut ContextualVariable_Scope<CurrentScope, *mut Scope> {
        ContextualVariable_CurrentScope_Scope_ptr_top_.p()
    }
}

impl ContextualVariable<CurrentSourceFile, SourceId> {
    #[inline]
    pub unsafe fn base_Get_33263() -> *mut SourceId {
        ContextualVariable_Scope::<CurrentSourceFile, SourceId>::Value(*Self::base_Top_b37e2())
    }

    #[inline]
    pub unsafe fn base_Top_b37e2() -> *mut *mut ContextualVariable_Scope<CurrentSourceFile, SourceId> {
        ContextualVariable_CurrentSourceFile_SourceId_top_.p()
    }
}

impl ContextualVariable<CurrentSourcePosition, SourcePosition> {
    #[inline]
    pub unsafe fn base_Get_1eb56() -> *mut SourcePosition {
        ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::Value(*Self::base_Top_72479())
    }

    #[inline]
    pub unsafe fn base_HasScope_a1420() -> bool { !(*Self::base_Top_72479()).is_null() }

    #[inline]
    pub unsafe fn base_Top_72479() -> *mut *mut ContextualVariable_Scope<CurrentSourcePosition, SourcePosition> {
        ContextualVariable_e4cb_top_.p()
    }
}

impl ContextualVariable<DiagnosticsFiles, vector_SourceId> {
    #[inline]
    pub unsafe fn base_Get_b4afa() -> *mut vector_SourceId {
        ContextualVariable_Scope::<DiagnosticsFiles, vector_SourceId>::Value(*Self::base_Top_f9e22())
    }

    #[inline]
    pub unsafe fn base_Top_f9e22() -> *mut *mut ContextualVariable_Scope<DiagnosticsFiles, vector_SourceId> {
        ContextualVariable_DiagnosticsFiles_vector_SourceId_top_.p()
    }
}

impl ContextualVariable<GlobalContext, GlobalContext> {
    #[inline]
    pub unsafe fn base_Get_43097() -> *mut GlobalContext {
        ContextualVariable_Scope::<GlobalContext, GlobalContext>::Value(*Self::base_Top_5069e())
    }

    #[inline]
    pub unsafe fn base_Top_5069e() -> *mut *mut ContextualVariable_Scope<GlobalContext, GlobalContext> {
        ContextualVariable_GlobalContext_GlobalContext_top_.p()
    }
}

impl ContextualVariable<ImplementationVisitor_CurrentCallable, *mut Callable> {
    #[inline]
    pub unsafe fn base_Get_c1ce8() -> *mut *mut Callable {
        ContextualVariable_Scope::<ImplementationVisitor_CurrentCallable, *mut Callable>::Value(*Self::base_Top_9d480())
    }

    #[inline]
    pub unsafe fn base_Top_9d480()
    -> *mut *mut ContextualVariable_Scope<ImplementationVisitor_CurrentCallable, *mut Callable> {
        ContextualVariable_CurrentCallable_Callable_ptr_top_.p()
    }
}

impl ContextualVariable<ImplementationVisitor_CurrentFileStreams, *mut GlobalContext_PerFileStreams> {
    #[inline]
    pub unsafe fn base_Get_5ffd3() -> *mut *mut GlobalContext_PerFileStreams {
        ContextualVariable_Scope::<ImplementationVisitor_CurrentFileStreams, *mut GlobalContext_PerFileStreams>::Value(
            *Self::base_Top_2d94b(),
        )
    }

    #[inline]
    pub unsafe fn base_HasScope_1376b() -> bool { !(*Self::base_Top_2d94b()).is_null() }

    #[inline]
    pub unsafe fn base_Top_2d94b()
    -> *mut *mut ContextualVariable_Scope<ImplementationVisitor_CurrentFileStreams, *mut GlobalContext_PerFileStreams>
    {
        ContextualVariable_5d6f_top_.p()
    }
}

impl ContextualVariable_6175 {
    #[inline]
    pub unsafe fn base_Get_df006() -> *mut __Cr_optional_695cf<VisitResult, __optional_move_base_VisitResult_0> {
        ContextualVariable_6175_Scope::Value(*Self::base_Top_a96da())
    }

    #[inline]
    pub unsafe fn base_Top_a96da() -> *mut *mut ContextualVariable_6175_Scope { ContextualVariable_6175_top_.p() }
}

impl ContextualVariable_b6f4 {
    #[inline]
    pub unsafe fn base_Get_9655c() -> *mut BindingsManager<LocalLabel> {
        ContextualVariable_b6f4_Scope::Value(*Self::base_Top_5ea30())
    }

    #[inline]
    pub unsafe fn base_Top_5ea30() -> *mut *mut ContextualVariable_b6f4_Scope { ContextualVariable_b6f4_top_.p() }
}

impl ContextualVariable_6d75 {
    #[inline]
    pub unsafe fn base_Get_79b4f() -> *mut BindingsManager<LocalValue> {
        ContextualVariable_6d75_Scope::Value(*Self::base_Top_39e3d())
    }

    #[inline]
    pub unsafe fn base_Top_39e3d() -> *mut *mut ContextualVariable_6d75_Scope { ContextualVariable_6d75_top_.p() }
}

impl ContextualVariable<KytheData, KytheData> {
    #[inline]
    pub unsafe fn base_Get_ec5f1() -> *mut KytheData {
        ContextualVariable_Scope::<KytheData, KytheData>::Value(*Self::base_Top_578f9())
    }

    #[inline]
    pub unsafe fn base_Top_578f9() -> *mut *mut ContextualVariable_Scope<KytheData, KytheData> {
        ContextualVariable_KytheData_KytheData_top_.p()
    }
}

impl ContextualVariable<LanguageServerData, LanguageServerData> {
    #[inline]
    pub unsafe fn base_Get_189dd() -> *mut LanguageServerData {
        ContextualVariable_Scope::<LanguageServerData, LanguageServerData>::Value(*Self::base_Top_aeede())
    }

    #[inline]
    pub unsafe fn base_Top_aeede() -> *mut *mut ContextualVariable_Scope<LanguageServerData, LanguageServerData> {
        ContextualVariable_e067_top_.p()
    }
}

impl ContextualVariable<Logger, Logger> {
    #[inline]
    pub unsafe fn base_Get_cd030() -> *mut Logger {
        ContextualVariable_Scope::<Logger, Logger>::Value(*Self::base_Top_a4b67())
    }

    #[inline]
    pub unsafe fn base_Top_a4b67() -> *mut *mut ContextualVariable_Scope<Logger, Logger> {
        ContextualVariable_Logger_Logger_top_.p()
    }
}

impl ContextualVariable<RustBorder, RustBorder> {
    #[inline]
    pub unsafe fn base_Get_e5828() -> *mut RustBorder {
        ContextualVariable_Scope::<RustBorder, RustBorder>::Value(*Self::base_Top_e9651())
    }

    #[inline]
    pub unsafe fn base_Top_e9651() -> *mut *mut ContextualVariable_Scope<RustBorder, RustBorder> {
        ContextualVariable_RustBorder_RustBorder_top_.p()
    }
}

impl ContextualVariable<SourceFileMap, SourceFileMap> {
    #[inline]
    pub unsafe fn base_Get_644c8() -> *mut SourceFileMap {
        ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::Value(*Self::base_Top_702bd())
    }

    #[inline]
    pub unsafe fn base_Top_702bd() -> *mut *mut ContextualVariable_Scope<SourceFileMap, SourceFileMap> {
        ContextualVariable_SourceFileMap_SourceFileMap_top_.p()
    }
}

impl ContextualVariable<TargetArchitecture, TargetArchitecture> {
    #[inline]
    pub unsafe fn base_Get_27c9d() -> *mut TargetArchitecture {
        ContextualVariable_Scope::<TargetArchitecture, TargetArchitecture>::Value(*Self::base_Top_02618())
    }

    #[inline]
    pub unsafe fn base_Top_02618() -> *mut *mut ContextualVariable_Scope<TargetArchitecture, TargetArchitecture> {
        ContextualVariable_6eec_top_.p()
    }
}

impl ContextualVariable<TorqueFileList, vector_string> {
    #[inline]
    pub unsafe fn base_Get_cb21c() -> *mut vector_string {
        ContextualVariable_Scope::<TorqueFileList, vector_string>::Value(*Self::base_Top_64cf7())
    }

    #[inline]
    pub unsafe fn base_Top_64cf7() -> *mut *mut ContextualVariable_Scope<TorqueFileList, vector_string> {
        ContextualVariable_TorqueFileList_vector_string_top_.p()
    }
}

impl ContextualVariable<TorqueMessages, vector_TorqueMessage> {
    #[inline]
    pub unsafe fn base_Get_fa0e3() -> *mut vector_TorqueMessage {
        ContextualVariable_Scope::<TorqueMessages, vector_TorqueMessage>::Value(*Self::base_Top_4ebf5())
    }

    #[inline]
    pub unsafe fn base_Top_4ebf5() -> *mut *mut ContextualVariable_Scope<TorqueMessages, vector_TorqueMessage> {
        ContextualVariable_TorqueMessages_aba8_top_.p()
    }
}

impl ContextualVariable<TypeOracle, TypeOracle> {
    #[inline]
    pub unsafe fn base_Get_236ad() -> *mut TypeOracle {
        ContextualVariable_Scope::<TypeOracle, TypeOracle>::Value(*Self::base_Top_c3e2d())
    }

    #[inline]
    pub unsafe fn base_Top_c3e2d() -> *mut *mut ContextualVariable_Scope<TypeOracle, TypeOracle> {
        ContextualVariable_TypeOracle_TypeOracle_top_.p()
    }
}

rt::thread_local! { pub static ContextualVariable_BuildFlags_BuildFlags_top_: *mut ContextualVariable_Scope<BuildFlags, BuildFlags>; }

rt::thread_local! { pub static ContextualVariable_CurrentAst_Ast_top_: *mut ContextualVariable_Scope<CurrentAst, Ast>; }

rt::thread_local! { pub static ContextualVariable_f770_top_: *mut ContextualVariable_Scope<CurrentCompilerOptions, TorqueCompilerOptions>; }

rt::thread_local! { pub static ContextualVariable_CurrentScope_Scope_ptr_top_: *mut ContextualVariable_Scope<CurrentScope, *mut Scope>; }

rt::thread_local! { pub static ContextualVariable_CurrentSourceFile_SourceId_top_: *mut ContextualVariable_Scope<CurrentSourceFile, SourceId>; }

rt::thread_local! { pub static ContextualVariable_e4cb_top_: *mut ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>; }

rt::thread_local! { pub static ContextualVariable_DiagnosticsFiles_vector_SourceId_top_: *mut ContextualVariable_Scope<DiagnosticsFiles, vector_SourceId>; }

rt::thread_local! { pub static ContextualVariable_GlobalContext_GlobalContext_top_: *mut ContextualVariable_Scope<GlobalContext, GlobalContext>; }

rt::thread_local! { pub static ContextualVariable_CurrentCallable_Callable_ptr_top_: *mut ContextualVariable_Scope<ImplementationVisitor_CurrentCallable, *mut Callable>; }

rt::thread_local! { pub static ContextualVariable_5d6f_top_: *mut ContextualVariable_Scope<ImplementationVisitor_CurrentFileStreams, *mut GlobalContext_PerFileStreams>; }

rt::thread_local! { pub static ContextualVariable_6175_top_: *mut ContextualVariable_6175_Scope; }

rt::thread_local! { pub static ContextualVariable_b6f4_top_: *mut ContextualVariable_b6f4_Scope; }

rt::thread_local! { pub static ContextualVariable_6d75_top_: *mut ContextualVariable_6d75_Scope; }

rt::thread_local! { pub static ContextualVariable_KytheData_KytheData_top_: *mut ContextualVariable_Scope<KytheData, KytheData>; }

rt::thread_local! { pub static ContextualVariable_e067_top_: *mut ContextualVariable_Scope<LanguageServerData, LanguageServerData>; }

rt::thread_local! { pub static ContextualVariable_Logger_Logger_top_: *mut ContextualVariable_Scope<Logger, Logger>; }

rt::thread_local! { pub static ContextualVariable_RustBorder_RustBorder_top_: *mut ContextualVariable_Scope<RustBorder, RustBorder>; }

rt::thread_local! { pub static ContextualVariable_SourceFileMap_SourceFileMap_top_: *mut ContextualVariable_Scope<SourceFileMap, SourceFileMap>; }

rt::thread_local! { pub static ContextualVariable_6eec_top_: *mut ContextualVariable_Scope<TargetArchitecture, TargetArchitecture>; }

rt::thread_local! { pub static ContextualVariable_TorqueFileList_vector_string_top_: *mut ContextualVariable_Scope<TorqueFileList, vector_string>; }

rt::thread_local! { pub static ContextualVariable_TorqueMessages_aba8_top_: *mut ContextualVariable_Scope<TorqueMessages, vector_TorqueMessage>; }

rt::thread_local! { pub static ContextualVariable_TypeOracle_TypeOracle_top_: *mut ContextualVariable_Scope<TypeOracle, TypeOracle>; }

impl ContextualVariable<CurrentCompilerOptions, TorqueCompilerOptions> {
    #[inline]
    pub unsafe fn base_Top_89b8a() -> *mut *mut ContextualVariable_Scope<CurrentCompilerOptions, TorqueCompilerOptions>
    {
        ContextualVariable_f770_top_.p()
    }
}
