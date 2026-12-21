// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/declaration-visitor.cc, src/torque/declaration-visitor.h

use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalStringBasicString, optional_2};
use crate::lib::ostream::{print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::vector::{TypeVector, VectorDeclarable, VectorTypePtr, vector};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{UNIMPLEMENTED_CODE_MESSAGE, fatal_no_security_impact};
use crate::src::torque::ast::{
    AbstractTypeDeclaration, Ast, AstNodeKind, BitFieldStructDeclaration, BuiltinDeclaration, CallableDeclaration,
    ClassDeclaration, ConstDeclaration, CppIncludeDeclaration, Declaration, ExternConstDeclaration,
    ExternalBuiltinDeclaration, ExternalMacroDeclaration, ExternalRuntimeDeclaration, GenericCallableDeclaration,
    GenericTypeDeclaration, Identifier, IntrinsicDeclaration, MacroDeclaration, NamespaceDeclaration,
    SpecializationDeclaration, Statement, StructDeclaration, TorqueBuiltinDeclaration, TorqueMacroDeclaration,
    TypeAliasDeclaration, TypeDeclaration, print_identifier,
};
use crate::src::torque::declarable::{
    Builtin, BuiltinFlag, BuiltinKind, Callable, CurrentScope, Declarable, ExternConstant, GenericCallable, Intrinsic,
    Macro, Namespace, NamespaceConstant, QualifiedName, RuntimeFunction, Scope, SpecializationRequester, TypeAlias,
    print_generic_callable,
};
use crate::src::torque::declarations::{Declarations, filter_declarables};
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::kythe_data::KytheData;
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{CurrentSourcePosition, SourcePosition};
use crate::src::torque::type_inference::TypeArgumentInference;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::type_visitor::TypeVisitor;
use crate::src::torque::types::{ParameterMode, Signature, SpecializationKey, Type, print_signature_2, print_type};
use crate::src::torque::utils::{
    MessageBuilder, error, error_i8_3, error_i8_i8, error_type, error_with_arg, report_error_2, report_error_i8_2,
    report_error_with_2_args, report_error_with_arg,
};
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PredeclarationVisitor {
    pub _empty: u8,
}

impl PredeclarationVisitor {
    #[inline]
    pub unsafe fn predeclare(ast: Ptr<Ast>) {
        rt::local!(current_namespace, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
        current_namespace.construct::<Namespace>(GlobalContext::get_default_namespace());
        let _current_namespace = rt::guard(current_namespace);
        let range: Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>> = ast.declarations();
        for child in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            rt::ok!(Self::predeclare_declaration(child));
        }
    }

    #[inline]
    pub unsafe fn predeclare_namespace_declaration(decl: Ptr<NamespaceDeclaration>) {
        rt::local!(current_scope, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
        current_scope.construct::<Namespace>(rt::ok!(get_or_create_namespace(decl.name.p())));
        let _current_scope = rt::guard(current_scope);
        for child in rt::values(decl.declarations.begin_mut().__i, decl.declarations.end_mut().__i) {
            rt::ok!(Self::predeclare_declaration(child));
        }
    }

    #[inline]
    pub unsafe fn predeclare_type_declaration(decl: Ptr<TypeDeclaration>) {
        let alias: Ptr<TypeAlias> = rt::ok!(Declarations::predeclare_type_alias(decl.name, decl, false));
        alias.set_position(decl.pos.p());
        alias.set_identifier_position(decl.name.pos.p());
        if GlobalContext::collect_kythe_data() {
            KytheData::add_type_definition(alias.cast());
        }
    }

    #[inline]
    pub unsafe fn predeclare_struct_declaration(decl: Ptr<StructDeclaration>) {
        let alias: Ptr<TypeAlias> = rt::ok!(Declarations::predeclare_type_alias(decl.name, decl.cast(), false));
        alias.set_position(decl.pos.p());
        alias.set_identifier_position(decl.name.pos.p());
        if GlobalContext::collect_kythe_data() {
            KytheData::add_type_definition(alias.cast());
        }
    }

    #[inline]
    pub unsafe fn predeclare_generic_type_declaration(generic_decl: Ptr<GenericTypeDeclaration>) {
        Declarations::declare_generic_type(generic_decl.declaration.name.value.p(), generic_decl);
    }

    #[inline]
    pub unsafe fn predeclare_generic_callable_declaration(generic_decl: Ptr<GenericCallableDeclaration>) {
        Declarations::declare_generic_callable(generic_decl.declaration.name.value.p(), generic_decl);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationVisitor {
    pub _empty: u8,
}

impl DeclarationVisitor {
    #[inline]
    pub unsafe fn visit(ast: Ptr<Ast>) {
        rt::local!(current_namespace, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
        current_namespace.construct::<Namespace>(GlobalContext::get_default_namespace());
        let _current_namespace = rt::guard(current_namespace);
        let range: Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>> = ast.declarations();
        for child in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            rt::ok!(Self::visit_declaration(child));
        }
    }

    #[inline]
    pub unsafe fn visit_namespace_declaration(decl: Ptr<NamespaceDeclaration>) {
        rt::local!(current_scope, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
        current_scope.construct::<Namespace>(rt::ok!(get_or_create_namespace(decl.name.p())));
        let _current_scope = rt::guard(current_scope);
        for child in rt::values(decl.declarations.begin_mut().__i, decl.declarations.end_mut().__i) {
            rt::ok!(Self::visit_declaration(child));
        }
    }

    #[inline]
    pub unsafe fn visit_type_declaration(decl: Ptr<TypeDeclaration>) {
        // Looking up the type will trigger type computation; this ensures errors
        // are reported even if the type is unused.
        rt::ok!(Declarations::lookup_type_identifier(decl.name));
    }

    #[inline]
    pub unsafe fn visit_struct_declaration(decl: Ptr<StructDeclaration>) {
        rt::ok!(Declarations::lookup_type_identifier(decl.name));
    }
}

pub unsafe fn get_or_create_namespace(name: Ptr<string>) -> Ptr<Namespace> {
    let mut existing_namespaces = rt::room!(vector<Ptr<Namespace>, allocator<Ptr<Namespace>>>);
    {
        rt::temp!(t, string);
        rt::temp!(t_2, QualifiedName);
        rt::temp!(t_3, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>);
        filter_declarables(existing_namespaces.p(), {
            rt::ok!(Declarations::try_lookup_shallow(t_3.p(), {
                *t_2.p().m() = QualifiedName::new({
                    *t.p().m() = string::new_copy(name);
                    t.live()
                });
                t_2.live()
            }));
            t_3.live()
        });
    }
    let _existing_namespaces = rt::guard(existing_namespaces.p());
    if existing_namespaces.empty() {
        return Declarations::declare_namespace(name);
    }
    // DCHECK_EQ(1, existing_namespaces.size());
    *existing_namespaces.front_mut()
}

impl PredeclarationVisitor {
    pub unsafe fn predeclare_declaration(decl: Ptr<Declaration>) {
        rt::local!(scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        scope.construct(decl.pos.p());
        let _scope = rt::guard(scope);
        match decl.kind {
            AstNodeKind::AbstractTypeDeclaration => {
                rt::ok!(Self::predeclare_type_declaration(AbstractTypeDeclaration::cast(decl.cast()).cast()));
            }
            AstNodeKind::TypeAliasDeclaration => {
                rt::ok!(Self::predeclare_type_declaration(TypeAliasDeclaration::cast(decl.cast()).cast()));
            }
            AstNodeKind::BitFieldStructDeclaration => {
                rt::ok!(Self::predeclare_type_declaration(BitFieldStructDeclaration::cast(decl.cast()).cast()));
            }
            AstNodeKind::ClassDeclaration => {
                rt::ok!(Self::predeclare_type_declaration(ClassDeclaration::cast(decl.cast()).cast()));
            }
            AstNodeKind::StructDeclaration => {
                rt::ok!(Self::predeclare_struct_declaration(StructDeclaration::cast(decl.cast())));
            }
            AstNodeKind::NamespaceDeclaration => {
                rt::ok!(Self::predeclare_namespace_declaration(NamespaceDeclaration::cast(decl.cast())));
            }
            AstNodeKind::GenericCallableDeclaration => {
                Self::predeclare_generic_callable_declaration(GenericCallableDeclaration::cast(decl.cast()));
            }
            AstNodeKind::GenericTypeDeclaration => {
                Self::predeclare_generic_type_declaration(GenericTypeDeclaration::cast(decl.cast()));
            }
            _ => {
                // Only processes type declaration nodes, namespaces and generics.
            }
        }
    }
}

impl DeclarationVisitor {
    pub unsafe fn visit_declaration(decl: Ptr<Declaration>) {
        rt::local!(scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        scope.construct(decl.pos.p());
        let _scope = rt::guard(scope);
        match decl.kind {
            AstNodeKind::AbstractTypeDeclaration => {
                rt::ok!(Self::visit_type_declaration(AbstractTypeDeclaration::cast(decl.cast()).cast()));
            }
            AstNodeKind::TypeAliasDeclaration => {
                rt::ok!(Self::visit_type_declaration(TypeAliasDeclaration::cast(decl.cast()).cast()));
            }
            AstNodeKind::BitFieldStructDeclaration => {
                rt::ok!(Self::visit_type_declaration(BitFieldStructDeclaration::cast(decl.cast()).cast()));
            }
            AstNodeKind::ClassDeclaration => {
                rt::ok!(Self::visit_type_declaration(ClassDeclaration::cast(decl.cast()).cast()));
            }
            AstNodeKind::StructDeclaration => {
                rt::ok!(Self::visit_struct_declaration(StructDeclaration::cast(decl.cast())));
            }
            AstNodeKind::GenericCallableDeclaration => {}
            AstNodeKind::GenericTypeDeclaration => {}
            AstNodeKind::SpecializationDeclaration => {
                rt::ok!(Self::visit_specialization_declaration(SpecializationDeclaration::cast(decl.cast())));
            }
            AstNodeKind::ExternConstDeclaration => {
                rt::ok!(Self::visit_extern_const_declaration(ExternConstDeclaration::cast(decl.cast())));
            }
            AstNodeKind::NamespaceDeclaration => {
                rt::ok!(Self::visit_namespace_declaration(NamespaceDeclaration::cast(decl.cast())));
            }
            AstNodeKind::ConstDeclaration => {
                rt::ok!(Self::visit_const_declaration(ConstDeclaration::cast(decl.cast())));
            }
            AstNodeKind::CppIncludeDeclaration => {
                Self::visit_cpp_include_declaration(CppIncludeDeclaration::cast(decl.cast()));
            }
            AstNodeKind::TorqueMacroDeclaration => {
                rt::ok!(Self::visit_torque_macro_declaration(TorqueMacroDeclaration::cast(decl.cast())));
            }
            AstNodeKind::TorqueBuiltinDeclaration => {
                rt::ok!(Self::visit_torque_builtin_declaration(TorqueBuiltinDeclaration::cast(decl.cast())));
            }
            AstNodeKind::ExternalMacroDeclaration => {
                rt::ok!(Self::visit_external_macro_declaration(ExternalMacroDeclaration::cast(decl.cast())));
            }
            AstNodeKind::ExternalBuiltinDeclaration => {
                rt::ok!(Self::visit_external_builtin_declaration(ExternalBuiltinDeclaration::cast(decl.cast())));
            }
            AstNodeKind::ExternalRuntimeDeclaration => {
                rt::ok!(Self::visit_external_runtime_declaration(ExternalRuntimeDeclaration::cast(decl.cast())));
            }
            AstNodeKind::IntrinsicDeclaration => {
                rt::ok!(Self::visit_intrinsic_declaration(IntrinsicDeclaration::cast(decl.cast())));
            }
            _ => {
                fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!());
            }
        }
    }

    pub unsafe fn create_builtin(
        decl: Ptr<BuiltinDeclaration>,
        external_name: Ptr<string>,
        readable_name: Ptr<string>,
        signature: Ptr<Signature>,
        use_counter_name: Ptr<OptionalStringBasicString>,
        body: optional_2<Ptr<Statement>>,
    ) -> Ptr<Builtin> {
        let javascript = decl.javascript_linkage;
        let varargs = decl.parameters.has_varargs;
        let kind: BuiltinKind = if !javascript {
            BuiltinKind::Stub
        } else if varargs {
            BuiltinKind::VarArgsJavaScript
        } else {
            BuiltinKind::FixedArgsJavaScript
        };
        let mut has_custom_interface_descriptor = false;
        let mut supports_tsa = false;
        if matches!(decl.kind, AstNodeKind::TorqueBuiltinDeclaration) {
            has_custom_interface_descriptor = decl.cast::<TorqueBuiltinDeclaration>().has_custom_interface_descriptor;
            supports_tsa = decl.cast::<TorqueBuiltinDeclaration>().supports_tsa;
        }
        if varargs && !javascript {
            {
                rt::temp!(t, MessageBuilder);
                error::<Ptr<Ptr<Identifier>>, 25, _, 28>(
                    t.p(),
                    Ptr::new(rt::literal(b"Rest parameters require \0")),
                    decl.name.p(),
                    Ptr::new(rt::literal(b" to be a JavaScript builtin\0")),
                );
                t.live();
            }
        }
        if javascript {
            if !signature.return_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_js_any_type())) {
                {
                    rt::temp!(t, MessageBuilder);
                    ({
                        error_with_arg::<Ptr<[i8; 60]>, [i8; 60]>(
                            t.p(),
                            Ptr::new(rt::literal(b"Return type of JavaScript-linkage builtins has to be JSAny.\0")),
                        );
                        t.live()
                    })
                    .position(decl.return_type.pos);
                }
            }
            // Validate the parameter types. In general, for JS builtins the parameters
            // must all be tagged values (JSAny). However, we currently allow declaring
            // "extern javascript" builtins with any parameter types. The reason is
            // that those are typically used for tailcalls, in which case we typically
            // need to supply the implicit parameters of the JS calling convention
            // (target, receiver, argc, etc.). It would probablu be nicer if we could
            // instead declare these parameters as js-implicit (like we do for
            // torque-defined javascript builtins) and then allow explicitly supplying
            // the implicit arguments during tailscalls. It's unclear though if that's
            // worth the effort. In particular, calls and tailcalls to javascript
            // builtins will emit CSA::call_js_builtin and CSA::TailCallJSBuiltin calls
            // which will validate the parameter types at C++ compile time.
            if !matches!(decl.kind, AstNodeKind::ExternalBuiltinDeclaration) {
                let mut i = signature.implicit_count;
                while i < signature.parameter_types.types.size() {
                    let parameter_type = *signature.parameter_types.types.index_mut(i);
                    if !rt::ok!(TypeOracle::get_js_any_type()).dyn_is_subtype_of(parameter_type) {
                        {
                            rt::temp!(t, MessageBuilder);
                            ({
                                error_with_arg::<Ptr<[i8; 75]>, [i8; 75]>(
                                    t.p(),
                                    Ptr::new(rt::literal(
                                        b"Parameters of JavaScript-linkage builtins have to be a supertype of JSAny.\0",
                                    )),
                                );
                                t.live()
                            })
                            .position((*decl.parameters.types.index_mut(i)).pos);
                        }
                    }
                    i += 1;
                }
            }
        }
        let mut i: usize = 0;
        while i < signature.types().size() {
            let parameter_type = *signature.types().index(i);
            if parameter_type.struct_supertype().to_bool() {
                {
                    rt::temp!(t, MessageBuilder);
                    rt::ok!(error_i8_3::<59, Ptr<Identifier>, 11, _>(
                        t.p(),
                        Ptr::new(rt::literal(b"Builtin do not support structs as arguments, but argument \0")),
                        signature.parameter_names.index_mut(i),
                        Ptr::new(rt::literal(b" has type \0")),
                        *signature.types().index(i),
                        Ptr::new(rt::literal(b".\0"))
                    ));
                    t.live();
                }
            }
            if parameter_type.is_float32() || parameter_type.is_float64() {
                if !has_custom_interface_descriptor {
                    {
                        rt::temp!(t, MessageBuilder);
                        rt::ok!(error_type::<Ptr<Ptr<Identifier>>, 9, _, 60, 15, Ptr<Identifier>, 176>(t.p(), Ptr::new(rt::literal(b"Builtin \0")), external_name, Ptr::new(rt::literal(b" needs a custom interface descriptor, because it uses type \0")), parameter_type, Ptr::new(rt::literal(b" for argument \0")), signature.parameter_names.index_mut(i), Ptr::new(rt::literal(b". One reason being that the default descriptor defines xmm0 to be the first floating point argument register, which is current used as scratch on ia32 and cannot be allocated.\0"))));
                        t.live();
                    }
                }
            }
            i += 1;
        }
        if signature.return_type.struct_supertype().to_bool() && javascript {
            {
                rt::temp!(t, MessageBuilder);
                rt::ok!(error_i8_i8::<72, _, 2>(
                    t.p(),
                    Ptr::new(rt::literal(b"Builtins with JS linkage cannot return structs, but the return type is \0")),
                    signature.return_type,
                    Ptr::new(rt::literal(b".\0"))
                ));
                t.live();
            }
        }
        if signature.return_type == rt::ok!(TypeOracle::get_void_type()) {
            {
                rt::temp!(t, MessageBuilder);
                error_with_arg::<Ptr<[i8; 39]>, [i8; 39]>(
                    t.p(),
                    Ptr::new(rt::literal(b"Builtins cannot have return type void.\0")),
                );
                t.live();
            }
        }
        let flags: Flags<BuiltinFlag, i32> = <Flags<BuiltinFlag, i32>>::from_flag_builtin_flag(BuiltinFlag::None);
        if has_custom_interface_descriptor {
            flags.bitor_assign(BuiltinFlag::CustomInterfaceDescriptor);
        }
        if supports_tsa {
            flags.bitor_assign(BuiltinFlag::SupportsTSA);
        }
        let builtin: Ptr<Builtin> = {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, Signature);
            rt::temp!(t_4, OptionalStringBasicString);
            Declarations::create_builtin(
                {
                    *t.p().m() = string::new_move(external_name);
                    t.live()
                },
                {
                    *t_2.p().m() = string::new_move(readable_name);
                    t_2.live()
                },
                kind,
                flags,
                {
                    t_3.p().construct_move(signature);
                    t_3.live()
                },
                {
                    t_4.p().construct_move_optional_move(use_counter_name);
                    t_4.live()
                },
                body,
            )
        };
        // TODO(v8:12261): Recheck this.
        // builtin->set_identifier_position(decl->name->pos);
        builtin
    }

    pub unsafe fn visit_external_builtin_declaration(decl: Ptr<ExternalBuiltinDeclaration>) {
        let builtin: Ptr<Builtin> = {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, Signature);
            rt::temp!(t_4, OptionalStringBasicString);
            rt::ok!(Self::create_builtin(
                decl.cast(),
                {
                    *t.p().m() = string::new_copy(decl.name.value.p());
                    t.live()
                },
                {
                    *t_2.p().m() = string::new_copy(decl.name.value.p());
                    t_2.live()
                },
                {
                    rt::ok!(TypeVisitor::make_signature(t_3.p(), decl.cast()));
                    t_3.live()
                },
                {
                    *t_4.p().m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
                    t_4.live()
                },
                optional_2::from_nullopt_t(NULLOPT)
            ))
        };
        builtin.set_identifier_position(decl.name.pos.p());
        Declarations::declare(decl.name.value.p(), builtin);
    }

    pub unsafe fn visit_external_runtime_declaration(decl: Ptr<ExternalRuntimeDeclaration>) {
        rt::local!(signature, Signature);
        rt::ok!(TypeVisitor::make_signature(signature, decl.cast()));
        let _signature = rt::guard(signature);
        if signature.parameter_types.types.empty() {
            {
                report_error_with_arg::<Ptr<[i8; 85]>, [i8; 85]>(Ptr::new(rt::literal(
                    b"Missing parameters for runtime function, at least the context parameter is required.\0",
                )));
                return rt::nothing();
            };
        }
        if !(*signature.parameter_types.types.index_mut(0) == rt::ok!(TypeOracle::get_context_type())
            || *signature.parameter_types.types.index_mut(0) == rt::ok!(TypeOracle::get_no_context_type()))
        {
            {
                report_error_with_2_args::<[i8; 111], _>(Ptr::new(rt::literal(b"first parameter to runtime functions has to be the context and have type Context or NoContext, but found type \0")), *signature.parameter_types.types.index_mut(0));
                return rt::nothing();
            };
        }
        if !(signature.return_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_strong_tagged_type()))
            || signature.return_type == rt::ok!(TypeOracle::get_void_type())
            || signature.return_type == rt::ok!(TypeOracle::get_never_type()))
        {
            {
                report_error_with_2_args::<[i8; 72], _>(
                    Ptr::new(rt::literal(b"runtime functions can only return strong tagged values, but found type \0")),
                    signature.return_type,
                );
                return rt::nothing();
            };
        }
        for parameter_type in
            rt::values(signature.parameter_types.types.begin_mut().__i, signature.parameter_types.types.end_mut().__i)
        {
            if !parameter_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_strong_tagged_type())) {
                {
                    report_error_with_2_args::<[i8; 74], _>(
                        Ptr::new(rt::literal(
                            b"runtime functions can only take strong tagged parameters, but found type \0",
                        )),
                        parameter_type,
                    );
                    return rt::nothing();
                };
            }
        }
        let function: Ptr<RuntimeFunction> =
            rt::ok!(Declarations::declare_runtime_function(decl.name.value.p(), signature));
        function.set_identifier_position(decl.name.pos.p());
        function.set_position(decl.pos.p());
        if GlobalContext::collect_kythe_data() {
            KytheData::add_function_definition(function.cast());
        }
    }

    pub unsafe fn visit_external_macro_declaration(decl: Ptr<ExternalMacroDeclaration>) {
        let macro_: Ptr<Macro> = {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_3, Signature);
            rt::temp!(t_2, OptionalStringBasicString);
            rt::ok!(Declarations::declare_macro(
                decl.name.value.p(),
                true,
                {
                    *t.p().m() = OptionalStringBasicString::from_value_3(decl.external_assembler_name.p());
                    t.live()
                },
                {
                    rt::ok!(TypeVisitor::make_signature(t_3.p(), decl.cast()));
                    t_3.live()
                },
                optional_2::from_nullopt_t(NULLOPT),
                {
                    t_2.p().construct_copy(decl.op.p());
                    t_2.live()
                },
                true
            ))
        };
        macro_.set_identifier_position(decl.name.pos.p());
        macro_.set_position(decl.pos.p());
        if GlobalContext::collect_kythe_data() {
            KytheData::add_function_definition(macro_.cast());
        }
    }

    pub unsafe fn visit_torque_builtin_declaration(decl: Ptr<TorqueBuiltinDeclaration>) {
        rt::local!(signature, Signature);
        rt::ok!(TypeVisitor::make_signature(signature, decl.cast()));
        let _signature = rt::guard(signature);
        if decl.use_counter_name.to_bool()
            && (signature.types().empty()
                || (*signature.types().index(0) != rt::ok!(TypeOracle::get_native_context_type())
                    && *signature.types().index(0) != rt::ok!(TypeOracle::get_context_type())))
        {
            {
                report_error_with_2_args::<[i8; 116], _>(Ptr::new(rt::literal(b"@incrementUseCounter requires the builtin's first parameter to be of type Context or NativeContext, but found type \0")), *signature.types().index(0));
                return rt::nothing();
            };
        }
        let builtin: Ptr<Builtin> = {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, Signature);
            rt::temp!(t_2, OptionalStringBasicString);
            rt::ok!(Self::create_builtin(
                decl.cast(),
                {
                    *t.p().m() = string::new_copy(decl.name.value.p());
                    t.live()
                },
                {
                    *t_3.p().m() = string::new_copy(decl.name.value.p());
                    t_3.live()
                },
                {
                    t_4.p().construct_copy(signature);
                    t_4.live()
                },
                {
                    t_2.p().construct_copy(decl.use_counter_name.p());
                    t_2.live()
                },
                decl.body
            ))
        };
        builtin.set_identifier_position(decl.name.pos.p());
        builtin.set_position(decl.pos.p());
        if GlobalContext::collect_kythe_data() {
            KytheData::add_function_definition(builtin.cast());
        }
        Declarations::declare(decl.name.value.p(), builtin);
    }

    pub unsafe fn visit_torque_macro_declaration(decl: Ptr<TorqueMacroDeclaration>) {
        let macro_: Ptr<Macro> = {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_3, Signature);
            rt::temp!(t_2, OptionalStringBasicString);
            rt::ok!(Declarations::declare_macro(
                decl.name.value.p(),
                decl.export_to_csa,
                {
                    *t.p().m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
                    t.live()
                },
                {
                    rt::ok!(TypeVisitor::make_signature(t_3.p(), decl.cast()));
                    t_3.live()
                },
                decl.body,
                {
                    t_2.p().construct_copy(decl.op.p());
                    t_2.live()
                },
                true
            ))
        };
        macro_.set_identifier_position(decl.name.pos.p());
        macro_.set_position(decl.pos.p());
        if decl.supports_tsa {
            macro_.set_supports_tsa(true);
        }
        if GlobalContext::collect_kythe_data() {
            KytheData::add_function_definition(macro_.cast());
        }
    }

    pub unsafe fn visit_intrinsic_declaration(decl: Ptr<IntrinsicDeclaration>) {
        {
            rt::temp!(t, Signature);
            rt::ok!(Declarations::declare_intrinsic(decl.name.value.p(), {
                rt::ok!(TypeVisitor::make_signature(t.p(), decl.cast()));
                t.live()
            }));
        }
    }

    pub unsafe fn visit_const_declaration(decl: Ptr<ConstDeclaration>) {
        let constant: Ptr<NamespaceConstant> = rt::ok!(Declarations::declare_namespace_constant(
            decl.name,
            rt::ok!(TypeVisitor::compute_type(decl.type_)),
            decl.expression
        ));
        if GlobalContext::collect_kythe_data() {
            KytheData::add_constant_definition(constant.cast());
        }
    }

    pub unsafe fn visit_specialization_declaration(decl: Ptr<SpecializationDeclaration>) {
        rt::local!(generic_list, vector<Ptr<GenericCallable>, allocator<Ptr<GenericCallable>>>);
        rt::ok!(Declarations::lookup_generic(generic_list, decl.name.value.p()));
        let _generic_list = rt::guard(generic_list);
        // Find the matching generic specialization based on the concrete parameter
        // list.
        let mut matching_generic: Ptr<GenericCallable> = Ptr::null();
        rt::local!(signature_with_types, Signature);
        rt::ok!(TypeVisitor::make_signature(signature_with_types, decl.cast()));
        let _signature_with_types = rt::guard(signature_with_types);
        {
            for generic in rt::values(generic_list.begin_mut().__i, generic_list.end_mut().__i) {
                // This argument inference is just to trigger constraint checking on the
                // generic arguments.
                rt::local!(inference, TypeArgumentInference);
                {
                    rt::temp!(t, TypeVector);
                    rt::temp!(t_2, VectorTypePtr);
                    rt::ok!(generic.infer_specialization_types(
                        inference,
                        {
                            rt::ok!(TypeVisitor::compute_type_vector(t.p(), decl.generic_parameters.p()));
                            t.live()
                        },
                        {
                            *t_2.p().m() = VectorTypePtr::new();
                            t_2.live()
                        }
                    ));
                }
                let _inference = rt::guard(inference);
                if inference.has_failed() {
                    continue;
                }
                rt::local!(generic_signature_with_types, Signature);
                {
                    rt::temp!(t, SpecializationKey<GenericCallable>);
                    rt::ok!(Self::make_specialized_signature(generic_signature_with_types, {
                        let v = t.p();
                        v.m().generic = generic;
                        rt::ok!(TypeVisitor::compute_type_vector(v.specialized_types.p(), decl.generic_parameters.p()));
                        t.live()
                    }));
                }
                let _generic_signature_with_types = rt::guard(generic_signature_with_types);
                if signature_with_types.has_same_types_as(generic_signature_with_types, ParameterMode::IgnoreImplicit) {
                    if !matching_generic.is_null() {
                        rt::local!(stream, stringstream);
                        stream.construct();
                        let _stream = rt::guard(stream);
                        print_str(
                            print_generic_callable(
                                print_str(
                                    print_generic_callable(
                                        print_str(
                                            print_identifier(
                                                print_str(
                                                    stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                                    c"specialization of ".p(),
                                                ),
                                                decl.name,
                                            ),
                                            c" is ambigous, it matches more than one generic declaration (".p(),
                                        ),
                                        matching_generic,
                                    ),
                                    c" and ".p(),
                                ),
                                generic,
                            ),
                            c")".p(),
                        );
                        {
                            rt::temp!(t, string);
                            {
                                report_error_with_arg::<string, string>({
                                    stream.str(t.p());
                                    t.live()
                                });
                                return rt::nothing();
                            }
                        }
                    }
                    matching_generic = generic;
                }
            }
        }
        if matching_generic.is_null() {
            rt::local!(stream, stringstream);
            stream.construct();
            let _stream = rt::guard(stream);
            if generic_list.empty() {
                print_identifier(
                    print_str(
                        stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        c"no generic defined with the name ".p(),
                    ),
                    decl.name,
                );
                {
                    rt::temp!(t, string);
                    {
                        report_error_with_arg::<string, string>({
                            stream.str(t.p());
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            print_str(
                print_identifier(
                    print_str(
                        stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        c"specialization of ".p(),
                    ),
                    decl.name,
                ),
                c" doesn't match any generic declaration\n".p(),
            );
            print_str(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"specialization signature:".p(),
            );
            rt::ok!(print_signature_2(
                print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n  ".p()),
                signature_with_types
            ));
            print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\ncandidates are:".p());
            for generic in rt::values(generic_list.begin_mut().__i, generic_list.end_mut().__i) {
                {
                    rt::temp!(t, SpecializationKey<GenericCallable>);
                    rt::temp!(t_2, Signature);
                    rt::ok!(print_signature_2(
                        print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n  ".p()),
                        {
                            rt::ok!(Self::make_specialized_signature(t_2.p(), {
                                let v = t.p();
                                v.m().generic = generic;
                                rt::ok!(TypeVisitor::compute_type_vector(
                                    v.specialized_types.p(),
                                    decl.generic_parameters.p()
                                ));
                                t.live()
                            }));
                            t_2.live()
                        }
                    ));
                }
            }
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        stream.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::add_definition(decl.name.pos, matching_generic.identifier_position());
        }
        let generic_declaration: Ptr<CallableDeclaration> = matching_generic.declaration();
        {
            rt::temp!(t, SpecializationKey<GenericCallable>);
            rt::ok!(Self::specialize(
                {
                    let v = t.p();
                    v.m().generic = matching_generic;
                    rt::ok!(TypeVisitor::compute_type_vector(v.specialized_types.p(), decl.generic_parameters.p()));
                    t.live()
                },
                generic_declaration,
                optional_2::from_value_2(decl),
                optional_2::from_value_2(decl.body),
                decl.pos
            ));
        }
    }

    pub unsafe fn visit_extern_const_declaration(decl: Ptr<ExternConstDeclaration>) {
        let type_: Ptr<Type> = rt::ok!(TypeVisitor::compute_type(decl.type_));
        if !type_.dyn_is_constexpr() {
            rt::local!(stream, stringstream);
            stream.construct();
            let _stream = rt::guard(stream);
            print_str(
                rt::ok!(print_type(
                    print_str(
                        stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        c"extern constants must have constexpr type, but found: \"".p()
                    ),
                    type_
                )),
                c"\"\n".p(),
            );
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        stream.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        let constant: Ptr<ExternConstant> = rt::ok!(Declarations::declare_extern_constant(
            decl.name,
            type_,
            Ptr::to(&mut rt::scoped(string::new_copy(decl.literal.p())).0)
        ));
        if GlobalContext::collect_kythe_data() {
            KytheData::add_constant_definition(constant.cast());
        }
    }

    pub unsafe fn visit_cpp_include_declaration(decl: Ptr<CppIncludeDeclaration>) {
        GlobalContext::add_cpp_include(
            Ptr::to(&mut rt::scoped(string::new_copy(decl.include_path.p())).0),
            decl.include_selector,
        );
    }

    pub unsafe fn declare_specialized_types(key: Ptr<SpecializationKey<GenericCallable>>) {
        let mut i: usize = 0;
        let generic_parameter_count: usize = key.generic.generic_parameters().size();
        if generic_parameter_count != key.specialized_types.size() {
            rt::local!(stream, stringstream);
            stream.construct();
            let _stream = rt::guard(stream);
            print_str(
                print_str(
                    print_string(
                        print_str(
                            stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                            c"Wrong generic argument count for specialization of \"".p(),
                        ),
                        key.generic.name(),
                    ),
                    c"\", expected: ".p(),
                )
                .shl_usize(generic_parameter_count),
                c", actual: ".p(),
            )
            .shl_usize(key.specialized_types.size());
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        stream.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        for type_ in rt::values(key.specialized_types.begin().__i, key.specialized_types.end().__i) {
            let generic_type_name = key.generic.generic_parameters().index(i).name;
            i = i.wrapping_add(1);
            let alias: Ptr<TypeAlias> = rt::ok!(Declarations::declare_type(generic_type_name, type_));
            alias.set_is_user_defined(false);
        }
    }

    pub unsafe fn make_specialized_signature(ret: Ptr<Signature>, key: Ptr<SpecializationKey<GenericCallable>>) {
        rt::local!(generic_scope, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
        generic_scope.construct_3(key.generic.parent_scope());
        let _generic_scope = rt::guard(generic_scope);
        // Create a temporary fake-namespace just to temporarily declare the
        // specialization aliases for the generic types to create a signature.
        rt::local!(tmp_namespace, Namespace);
        tmp_namespace
            .construct(Ptr::to(&mut rt::scoped(string::with_value(c"_tmp".p(), rt::zeroed!(allocator<i8>))).0));
        let _tmp_namespace = rt::guard(tmp_namespace);
        rt::local!(tmp_namespace_scope, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
        tmp_namespace_scope.construct(tmp_namespace);
        let _tmp_namespace_scope = rt::guard(tmp_namespace_scope);
        rt::ok!(Self::declare_specialized_types(key));
        rt::ok!(TypeVisitor::make_signature(ret, key.generic.declaration()));
    }

    pub unsafe fn specialize_implicit(key: Ptr<SpecializationKey<GenericCallable>>) -> Ptr<Callable> {
        let body: optional_2<Ptr<Statement>> = key.generic.callable_body();
        if !body.to_bool() && IntrinsicDeclaration::dynamic_cast(key.generic.declaration().cast()).is_null() {
            {
                report_error_2::<SourcePosition, 27, string, 14, _, 15, SourcePosition>(
                    Ptr::new(rt::literal(b"missing specialization of \0")),
                    key.generic.name(),
                    Ptr::new(rt::literal(b" with types <\0")),
                    key.specialized_types.p(),
                    Ptr::new(rt::literal(b"> declared at \0")),
                    Ptr::to(&mut key.generic.position()),
                );
                return rt::nothing();
            };
        }
        rt::local!(requester, SpecializationRequester);
        requester.construct(
            *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            *ContextualVariable::<CurrentScope, Ptr<Scope>>::get(),
            Ptr::to(&mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0),
        );
        let _requester = rt::guard(requester);
        rt::local!(generic_scope, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
        generic_scope.construct_3(key.generic.parent_scope());
        let _generic_scope = rt::guard(generic_scope);
        let result: Ptr<Callable> = rt::ok!(Self::specialize(
            key,
            key.generic.declaration(),
            optional_2::from_nullopt_t(NULLOPT),
            body,
            *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()
        ));
        result.set_is_user_defined(false);
        requester.name.assign_str_str_2(result.readable_name());
        result.set_specialization_requester(requester);
        rt::local!(callable_scope, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
        callable_scope.construct(result);
        let _callable_scope = rt::guard(callable_scope);
        rt::ok!(Self::declare_specialized_types(key));
        result
    }

    pub unsafe fn specialize(
        key: Ptr<SpecializationKey<GenericCallable>>,
        declaration: Ptr<CallableDeclaration>,
        explicit_specialization: optional_2<Ptr<SpecializationDeclaration>>,
        body: optional_2<Ptr<Statement>>,
        mut position: SourcePosition,
    ) -> Ptr<Callable> {
        rt::local!(pos_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        pos_scope.construct(position.p());
        let _pos_scope = rt::guard(pos_scope);
        let generic_parameter_count: usize = key.generic.generic_parameters().size();
        if generic_parameter_count != key.specialized_types.size() {
            rt::local!(stream, stringstream);
            stream.construct();
            let _stream = rt::guard(stream);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(
                        print_str(
                            print_identifier(
                                print_str(
                                    print_string(
                                        print_str(
                                            stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                            c"number of template parameters (".p(),
                                        ),
                                        {
                                            to_string_usize(t.p().raw(), key.specialized_types.size());
                                            t.live()
                                        },
                                    ),
                                    c") to intantiation of generic ".p(),
                                ),
                                declaration.name,
                            ),
                            c" doesnt match the generic's declaration (".p(),
                        ),
                        {
                            to_string_usize(t_2.p().raw(), generic_parameter_count);
                            t_2.live()
                        },
                    ),
                    c")".p(),
                );
            }
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        stream.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        if key.generic.get_specialization(key.specialized_types.p()).to_bool() {
            {
                report_error_i8_2::<36, 14, _>(
                    Ptr::new(rt::literal(b"cannot redeclare specialization of \0")),
                    key.generic.name(),
                    Ptr::new(rt::literal(b" with types <\0")),
                    key.specialized_types.p(),
                    Ptr::new(rt::literal(b">\0")),
                );
                return rt::nothing();
            };
        }
        rt::local!(type_signature, Signature);
        if explicit_specialization.to_bool() {
            rt::ok!(TypeVisitor::make_signature(type_signature, (*explicit_specialization.deref_mut()).cast()));
        } else {
            rt::ok!(Self::make_specialized_signature(type_signature, key));
        }
        let _type_signature = rt::guard(type_signature);
        rt::local!(generated_name, string);
        rt::ok!(Declarations::get_generated_callable_name(
            generated_name,
            declaration.name.value.p(),
            key.specialized_types.p()
        ));
        let _generated_name = rt::guard(generated_name);
        rt::local!(readable_name, stringstream);
        readable_name.construct();
        let _readable_name = rt::guard(readable_name);
        print_str(
            print_string(
                readable_name.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                declaration.name.value.p(),
            ),
            c"<".p(),
        );
        let mut first = true;
        {
            for t in rt::values(key.specialized_types.begin().__i, key.specialized_types.end().__i) {
                if !first {
                    print_str(readable_name.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c", ".p());
                }
                rt::ok!(print_type(readable_name.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), t));
                first = false;
            }
        }
        print_str(readable_name.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c">".p());
        let callable: Ptr<Callable> = if !MacroDeclaration::dynamic_cast(declaration.cast()).is_null() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, Signature);
                rt::ok!(Declarations::create_torque_macro(
                    {
                        *t.p().m() = string::new_copy(generated_name);
                        t.live()
                    },
                    {
                        readable_name.str(t_2.p());
                        t_2.live()
                    },
                    false,
                    {
                        t_3.p().construct_copy(type_signature);
                        t_3.live()
                    },
                    optional_2::from_value_2(*body.deref_mut()),
                    true
                ))
                .cast()
            }
        } else if !IntrinsicDeclaration::dynamic_cast(declaration.cast()).is_null() {
            rt::ok!(Declarations::create_intrinsic(declaration.name.value.p(), type_signature)).cast()
        } else {
            let builtin: Ptr<BuiltinDeclaration> = BuiltinDeclaration::cast(declaration.cast());
            rt::scoped!(OptionalStringBasicString, use_counter_name = OptionalStringBasicString::new());
            let torque_builtin: Ptr<TorqueBuiltinDeclaration> = TorqueBuiltinDeclaration::dynamic_cast(builtin.cast());
            if !torque_builtin.is_null() {
                use_counter_name.assign_optional(torque_builtin.use_counter_name.p());
            } else {
                use_counter_name.assign(NULLOPT);
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, Signature);
                rt::temp!(t_4, OptionalStringBasicString);
                rt::ok!(Self::create_builtin(
                    builtin,
                    {
                        GlobalContext::make_unique_name(t.p(), generated_name);
                        t.live()
                    },
                    {
                        readable_name.str(t_2.p());
                        t_2.live()
                    },
                    {
                        t_3.p().construct_copy(type_signature);
                        t_3.live()
                    },
                    {
                        t_4.p().construct_copy(use_counter_name.p());
                        t_4.live()
                    },
                    optional_2::from_value_2(*body.deref_mut())
                ))
                .cast()
            }
        };
        callable.set_identifier_position(if explicit_specialization.to_bool() {
            (*explicit_specialization.deref_mut()).name.pos.p()
        } else {
            declaration.name.pos.p()
        });
        if GlobalContext::collect_kythe_data() && Intrinsic::dynamic_cast(callable.cast()).is_null() {
            KytheData::add_function_definition(callable);
        }
        rt::ok!(key.generic.add_specialization(key.specialized_types.p(), callable));
        callable
    }
}

impl PredeclarationVisitor {
    pub unsafe fn resolve_predeclarations() {
        let all_declarables: Ptr<VectorDeclarable> = GlobalContext::all_declarables();
        let mut i: usize = 0;
        while i < all_declarables.size() {
            let declarable: Ptr<Declarable> = all_declarables.index(i).get();
            let alias: Ptr<TypeAlias> = TypeAlias::dynamic_cast(declarable);
            if !alias.is_null() {
                rt::local!(scope_activator, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
                scope_activator.construct_3(alias.parent_scope());
                let _scope_activator = rt::guard(scope_activator);
                rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                position_activator.construct(Ptr::to(&mut alias.position()));
                let _position_activator = rt::guard(position_activator);
                rt::ok!(alias.resolve());
            }
            i += 1;
        }
    }
}
