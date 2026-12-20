// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/declaration-visitor.cc, src/torque/declaration-visitor.h

use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalStringBasicString, optional};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::lib::vector::{
    VectorDeclarablePtrAllocator, VectorDeclarableUniquePtrAllocator, VectorDeclarationPtrAllocator,
    VectorGenericCallablePtrAllocator, VectorGenericParameter, VectorIdentifier_2, VectorNamespacePtrAllocator,
    VectorTypeExpression, VectorTypePtrAllocator, VectorTypePtrOptionalAllocator,
};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{UNIMPLEMENTED_CODE_MESSAGE, fatal_no_security_impact};
use crate::src::torque::ast::{
    AbstractTypeDeclaration, Ast, AstNode, AstNodeKind, BitFieldStructDeclaration, BuiltinDeclaration,
    CallableDeclaration, ClassDeclaration, ConstDeclaration, CppIncludeDeclaration, Declaration,
    ExternConstDeclaration, ExternalBuiltinDeclaration, ExternalMacroDeclaration, ExternalRuntimeDeclaration,
    GenericCallableDeclaration, GenericTypeDeclaration, Identifier, IntrinsicDeclaration, MacroDeclaration,
    NamespaceDeclaration, SpecializationDeclaration, Statement, StructDeclaration, TorqueBuiltinDeclaration,
    TorqueMacroDeclaration, TypeAliasDeclaration, TypeDeclaration, print_identifier,
};
use crate::src::torque::declarable::{
    Builtin, BuiltinFlag, BuiltinKind, Callable, CurrentScope, Declarable, ExternConstant, GenericCallable,
    GenericDeclarableVtable, Intrinsic, Macro, Namespace, NamespaceConstant, QualifiedName, RuntimeFunction, Scope,
    SpecializationRequester, TypeAlias, Value, print_generic_callable,
};
use crate::src::torque::declarations::{Declarations, filter_declarables};
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::kythe_data::KytheData;
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{CurrentSourcePosition, SourcePosition};
use crate::src::torque::type_inference::TypeArgumentInference;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::type_visitor::TypeVisitor;
use crate::src::torque::types::{
    ParameterMode, Signature, SpecializationKey, Type, TypeVtable, print_signature_2, print_type,
};
use crate::src::torque::utils::{
    MessageBuilder, error, error_i8_4, error_i8_6, error_i8_7, error_type, report_error, report_error_5,
    report_error_i8, report_error_i8_3,
};
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PredeclarationVisitor {
    pub _empty: u8,
}

impl PredeclarationVisitor {
    #[inline]
    pub unsafe fn predeclare(ast: *mut Ast) {
        rt::local!(current_namespace, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_5::<Namespace>(
            current_namespace,
            GlobalContext::get_default_namespace(),
        );
        let _current_namespace = rt::guard(current_namespace);
        let range: *mut VectorDeclarationPtrAllocator = Ast::declarations(ast);
        for child in
            rt::values(VectorDeclarationPtrAllocator::begin(range).__i, VectorDeclarationPtrAllocator::end(range).__i)
        {
            rt::ok!(Self::predeclare_declaration(child));
        }
    }

    #[inline]
    pub unsafe fn predeclare_namespace_declaration(decl: *mut NamespaceDeclaration) {
        rt::local!(current_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_5::<Namespace>(
            current_scope,
            rt::ok!(get_or_create_namespace(&raw const (*decl).name)),
        );
        let _current_scope = rt::guard(current_scope);
        for child in rt::values(
            VectorDeclarationPtrAllocator::begin(&raw mut (*decl).declarations).__i,
            VectorDeclarationPtrAllocator::end(&raw mut (*decl).declarations).__i,
        ) {
            rt::ok!(Self::predeclare_declaration(child));
        }
    }

    #[inline]
    pub unsafe fn predeclare_type_declaration(decl: *mut TypeDeclaration) {
        let alias: *mut TypeAlias = rt::ok!(Declarations::predeclare_type_alias((*decl).name, decl, false));
        Declarable::set_position(alias as *mut Declarable, &raw const (*decl).base.base.pos);
        Declarable::set_identifier_position(alias as *mut Declarable, &raw const (*(*decl).name).base.pos);
        if GlobalContext::collect_kythe_data() {
            KytheData::add_type_definition(alias as *const Declarable);
        }
    }

    #[inline]
    pub unsafe fn predeclare_struct_declaration(decl: *mut StructDeclaration) {
        let alias: *mut TypeAlias =
            rt::ok!(Declarations::predeclare_type_alias((*decl).base.name, decl as *mut TypeDeclaration, false));
        Declarable::set_position(alias as *mut Declarable, &raw const (*(decl as *mut AstNode)).pos);
        Declarable::set_identifier_position(alias as *mut Declarable, &raw const (*(*decl).base.name).base.pos);
        if GlobalContext::collect_kythe_data() {
            KytheData::add_type_definition(alias as *const Declarable);
        }
    }

    #[inline]
    pub unsafe fn predeclare_generic_type_declaration(generic_decl: *mut GenericTypeDeclaration) {
        Declarations::declare_generic_type(&raw const (*(*(*generic_decl).declaration).name).value, generic_decl);
    }

    #[inline]
    pub unsafe fn predeclare_generic_callable_declaration(generic_decl: *mut GenericCallableDeclaration) {
        Declarations::declare_generic_callable(&raw const (*(*(*generic_decl).declaration).name).value, generic_decl);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationVisitor {
    pub _empty: u8,
}

impl DeclarationVisitor {
    #[inline]
    pub unsafe fn visit(ast: *mut Ast) {
        rt::local!(current_namespace, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_5::<Namespace>(
            current_namespace,
            GlobalContext::get_default_namespace(),
        );
        let _current_namespace = rt::guard(current_namespace);
        let range: *mut VectorDeclarationPtrAllocator = Ast::declarations(ast);
        for child in
            rt::values(VectorDeclarationPtrAllocator::begin(range).__i, VectorDeclarationPtrAllocator::end(range).__i)
        {
            rt::ok!(Self::visit_declaration(child));
        }
    }

    #[inline]
    pub unsafe fn visit_namespace_declaration(decl: *mut NamespaceDeclaration) {
        rt::local!(current_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_5::<Namespace>(
            current_scope,
            rt::ok!(get_or_create_namespace(&raw const (*decl).name)),
        );
        let _current_scope = rt::guard(current_scope);
        for child in rt::values(
            VectorDeclarationPtrAllocator::begin(&raw mut (*decl).declarations).__i,
            VectorDeclarationPtrAllocator::end(&raw mut (*decl).declarations).__i,
        ) {
            rt::ok!(Self::visit_declaration(child));
        }
    }

    #[inline]
    pub unsafe fn visit_type_declaration(decl: *mut TypeDeclaration) {
        // Looking up the type will trigger type computation; this ensures errors
        // are reported even if the type is unused.
        rt::ok!(Declarations::lookup_type_identifier((*decl).name));
    }

    #[inline]
    pub unsafe fn visit_struct_declaration(decl: *mut StructDeclaration) {
        rt::ok!(Declarations::lookup_type_identifier((*decl).base.name));
    }
}

pub unsafe fn get_or_create_namespace(name: *const basic_string<i8>) -> *mut Namespace {
    let mut existing_namespaces = rt::room!(VectorNamespacePtrAllocator);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, QualifiedName);
        rt::temp!(t_3, VectorDeclarablePtrAllocator);
        filter_declarables::<Namespace>(&raw mut existing_namespaces, {
            rt::ok!(Declarations::try_lookup_shallow(t_3.p(), {
                QualifiedName::construct(t_2.p(), {
                    <basic_string<i8>>::construct_copy(t.p(), name);
                    t.live()
                });
                t_2.live()
            }));
            t_3.live()
        });
    }
    let _existing_namespaces = rt::guard(&raw mut existing_namespaces);
    if VectorNamespacePtrAllocator::empty(&raw const existing_namespaces) {
        return Declarations::declare_namespace(name);
    }
    *VectorNamespacePtrAllocator::front(&raw mut existing_namespaces)
}

impl PredeclarationVisitor {
    pub unsafe fn predeclare_declaration(decl: *mut Declaration) {
        rt::local!(scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(scope, &raw mut (*decl).base.pos);
        let _scope = rt::guard(scope);
        match (*decl).base.kind {
            AstNodeKind::AbstractTypeDeclaration => {
                rt::ok!(Self::predeclare_type_declaration(
                    AbstractTypeDeclaration::cast(decl as *mut AstNode) as *mut TypeDeclaration
                ));
            }
            AstNodeKind::TypeAliasDeclaration => {
                rt::ok!(Self::predeclare_type_declaration(
                    TypeAliasDeclaration::cast(decl as *mut AstNode) as *mut TypeDeclaration
                ));
            }
            AstNodeKind::BitFieldStructDeclaration => {
                rt::ok!(Self::predeclare_type_declaration(
                    BitFieldStructDeclaration::cast(decl as *mut AstNode) as *mut TypeDeclaration
                ));
            }
            AstNodeKind::ClassDeclaration => {
                rt::ok!(Self::predeclare_type_declaration(
                    ClassDeclaration::cast(decl as *mut AstNode) as *mut TypeDeclaration
                ));
            }
            AstNodeKind::StructDeclaration => {
                rt::ok!(Self::predeclare_struct_declaration(StructDeclaration::cast(decl as *mut AstNode)));
            }
            AstNodeKind::NamespaceDeclaration => {
                rt::ok!(Self::predeclare_namespace_declaration(NamespaceDeclaration::cast(decl as *mut AstNode)));
            }
            AstNodeKind::GenericCallableDeclaration => {
                Self::predeclare_generic_callable_declaration(GenericCallableDeclaration::cast(decl as *mut AstNode));
            }
            AstNodeKind::GenericTypeDeclaration => {
                Self::predeclare_generic_type_declaration(GenericTypeDeclaration::cast(decl as *mut AstNode));
            }
            _ => {
                // Only processes type declaration nodes, namespaces and generics.
            }
        }
    }
}

impl DeclarationVisitor {
    pub unsafe fn visit_declaration(decl: *mut Declaration) {
        rt::local!(scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(scope, &raw mut (*decl).base.pos);
        let _scope = rt::guard(scope);
        match (*decl).base.kind {
            AstNodeKind::AbstractTypeDeclaration => {
                rt::ok!(Self::visit_type_declaration(
                    AbstractTypeDeclaration::cast(decl as *mut AstNode) as *mut TypeDeclaration
                ));
            }
            AstNodeKind::TypeAliasDeclaration => {
                rt::ok!(Self::visit_type_declaration(
                    TypeAliasDeclaration::cast(decl as *mut AstNode) as *mut TypeDeclaration
                ));
            }
            AstNodeKind::BitFieldStructDeclaration => {
                rt::ok!(Self::visit_type_declaration(
                    BitFieldStructDeclaration::cast(decl as *mut AstNode) as *mut TypeDeclaration
                ));
            }
            AstNodeKind::ClassDeclaration => {
                rt::ok!(Self::visit_type_declaration(
                    ClassDeclaration::cast(decl as *mut AstNode) as *mut TypeDeclaration
                ));
            }
            AstNodeKind::StructDeclaration => {
                rt::ok!(Self::visit_struct_declaration(StructDeclaration::cast(decl as *mut AstNode)));
            }
            AstNodeKind::GenericCallableDeclaration => {}
            AstNodeKind::GenericTypeDeclaration => {}
            AstNodeKind::SpecializationDeclaration => {
                rt::ok!(Self::visit_specialization_declaration(SpecializationDeclaration::cast(decl as *mut AstNode)));
            }
            AstNodeKind::ExternConstDeclaration => {
                rt::ok!(Self::visit_extern_const_declaration(ExternConstDeclaration::cast(decl as *mut AstNode)));
            }
            AstNodeKind::NamespaceDeclaration => {
                rt::ok!(Self::visit_namespace_declaration(NamespaceDeclaration::cast(decl as *mut AstNode)));
            }
            AstNodeKind::ConstDeclaration => {
                rt::ok!(Self::visit_const_declaration(ConstDeclaration::cast(decl as *mut AstNode)));
            }
            AstNodeKind::CppIncludeDeclaration => {
                Self::visit_cpp_include_declaration(CppIncludeDeclaration::cast(decl as *mut AstNode));
            }
            AstNodeKind::TorqueMacroDeclaration => {
                rt::ok!(Self::visit_torque_macro_declaration(TorqueMacroDeclaration::cast(decl as *mut AstNode)));
            }
            AstNodeKind::TorqueBuiltinDeclaration => {
                rt::ok!(Self::visit_torque_builtin_declaration(TorqueBuiltinDeclaration::cast(decl as *mut AstNode)));
            }
            AstNodeKind::ExternalMacroDeclaration => {
                rt::ok!(Self::visit_external_macro_declaration(ExternalMacroDeclaration::cast(decl as *mut AstNode)));
            }
            AstNodeKind::ExternalBuiltinDeclaration => {
                rt::ok!(Self::visit_external_builtin_declaration(ExternalBuiltinDeclaration::cast(
                    decl as *mut AstNode
                )));
            }
            AstNodeKind::ExternalRuntimeDeclaration => {
                rt::ok!(Self::visit_external_runtime_declaration(ExternalRuntimeDeclaration::cast(
                    decl as *mut AstNode
                )));
            }
            AstNodeKind::IntrinsicDeclaration => {
                rt::ok!(Self::visit_intrinsic_declaration(IntrinsicDeclaration::cast(decl as *mut AstNode)));
            }
            _ => {
                fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!());
            }
        }
    }

    pub unsafe fn create_builtin(
        decl: *mut BuiltinDeclaration,
        external_name: *mut basic_string<i8>,
        readable_name: *mut basic_string<i8>,
        signature: *mut Signature,
        use_counter_name: *mut OptionalStringBasicString,
        body: optional<*mut Statement>,
    ) -> *mut Builtin {
        let javascript = (*decl).javascript_linkage;
        let varargs = (*decl).base.parameters.has_varargs;
        let kind: BuiltinKind = if !javascript {
            BuiltinKind::Stub
        } else if varargs {
            BuiltinKind::VarArgsJavaScript
        } else {
            BuiltinKind::FixedArgsJavaScript
        };
        let mut has_custom_interface_descriptor = false;
        let mut supports_tsa = false;
        if matches!((*(decl as *mut AstNode)).kind, AstNodeKind::TorqueBuiltinDeclaration) {
            has_custom_interface_descriptor =
                (*(decl as *mut TorqueBuiltinDeclaration)).has_custom_interface_descriptor;
            supports_tsa = (*(decl as *mut TorqueBuiltinDeclaration)).supports_tsa;
        }
        if varargs && !javascript {
            {
                rt::temp!(t, MessageBuilder);
                error_i8_6::<25, *mut *mut Identifier, 28, *mut *mut Identifier>(
                    t.p(),
                    rt::literal(b"Rest parameters require \0"),
                    &raw mut (*decl).base.name,
                    rt::literal(b" to be a JavaScript builtin\0"),
                );
                t.live();
            }
        }
        if javascript {
            if !((**((*signature).return_type as *const *const TypeVtable)).is_subtype_of)(
                (*signature).return_type,
                rt::ok!(TypeOracle::get_js_any_type()),
            ) {
                {
                    rt::temp!(t, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error::<*const [i8; 60], *const [i8; 60]>(
                                t.p(),
                                rt::literal(b"Return type of JavaScript-linkage builtins has to be JSAny.\0"),
                            );
                            t.live()
                        },
                        (*(*decl).base.return_type).base.pos,
                    );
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
            if !matches!((*(decl as *mut AstNode)).kind, AstNodeKind::ExternalBuiltinDeclaration) {
                let mut i = (*signature).implicit_count;
                while i < VectorTypePtrAllocator::size(&raw const (*signature).parameter_types.types) {
                    let parameter_type = *VectorTypePtrAllocator::index(&raw mut (*signature).parameter_types.types, i);
                    let object = rt::ok!(TypeOracle::get_js_any_type());
                    if !((**(object as *const *const TypeVtable)).is_subtype_of)(object, parameter_type) {
                        {
                            rt::temp!(t, MessageBuilder);
                            MessageBuilder::position(
                                {
                                    error::<*const [i8; 75], *const [i8; 75]>(t.p(), rt::literal(b"Parameters of JavaScript-linkage builtins have to be a supertype of JSAny.\0"));
                                    t.live()
                                },
                                (**VectorTypeExpression::index(&raw mut (*decl).base.parameters.types, i)).base.pos,
                            );
                        }
                    }
                    i += 1;
                }
            }
        }
        let mut i: usize = 0;
        while i < VectorTypePtrAllocator::size(Signature::types(signature)) {
            let parameter_type = *VectorTypePtrAllocator::index_const(Signature::types(signature), i);
            if Type::struct_supertype(parameter_type).to_bool() {
                {
                    rt::temp!(t, MessageBuilder);
                    rt::ok!(error_i8_4::<59, *mut *mut Identifier, 11, Type>(
                        t.p(),
                        rt::literal(b"Builtin do not support structs as arguments, but argument \0"),
                        VectorIdentifier_2::index(&raw mut (*signature).parameter_names, i),
                        rt::literal(b" has type \0"),
                        *VectorTypePtrAllocator::index_const(Signature::types(signature), i),
                        rt::literal(b".\0")
                    ));
                    t.live();
                }
            }
            if Type::is_float32(parameter_type) || Type::is_float64(parameter_type) {
                if !has_custom_interface_descriptor {
                    {
                        rt::temp!(t, MessageBuilder);
                        rt::ok!(error_type::<9, *mut basic_string<i8>, 60, 15, *mut Identifier, 176, *mut *mut Identifier>(t.p(), rt::literal(b"Builtin \0"), external_name, rt::literal(b" needs a custom interface descriptor, because it uses type \0"), parameter_type, rt::literal(b" for argument \0"), VectorIdentifier_2::index(&raw mut (*signature).parameter_names, i), rt::literal(b". One reason being that the default descriptor defines xmm0 to be the first floating point argument register, which is current used as scratch on ia32 and cannot be allocated.\0")));
                        t.live();
                    }
                }
            }
            i += 1;
        }
        if Type::struct_supertype((*signature).return_type).to_bool() && javascript {
            {
                rt::temp!(t, MessageBuilder);
                rt::ok!(error_i8_7::<72, Type, 2>(
                    t.p(),
                    rt::literal(b"Builtins with JS linkage cannot return structs, but the return type is \0"),
                    (*signature).return_type,
                    rt::literal(b".\0")
                ));
                t.live();
            }
        }
        if (*signature).return_type == rt::ok!(TypeOracle::get_void_type()) {
            {
                rt::temp!(t, MessageBuilder);
                error::<*const [i8; 39], *const [i8; 39]>(
                    t.p(),
                    rt::literal(b"Builtins cannot have return type void.\0"),
                );
                t.live();
            }
        }
        let mut flags: Flags<BuiltinFlag, i32> = <Flags<BuiltinFlag, i32>>::from_flag_builtin_flag(BuiltinFlag::None);
        if has_custom_interface_descriptor {
            <Flags<BuiltinFlag, i32>>::bitor_assign(&raw mut flags, BuiltinFlag::CustomInterfaceDescriptor);
        }
        if supports_tsa {
            <Flags<BuiltinFlag, i32>>::bitor_assign(&raw mut flags, BuiltinFlag::SupportsTSA);
        }
        let builtin: *mut Builtin = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, Signature);
            rt::temp!(t_4, OptionalStringBasicString);
            Declarations::create_builtin(
                {
                    <basic_string<i8>>::construct_move(t.p(), external_name);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_move(t_2.p(), readable_name);
                    t_2.live()
                },
                kind,
                flags,
                {
                    Signature::construct_move(t_3.p(), signature);
                    t_3.live()
                },
                {
                    OptionalStringBasicString::construct_move(t_4.p(), use_counter_name);
                    t_4.live()
                },
                body,
            )
        };
        // TODO(v8:12261): Recheck this.
        // builtin->set_identifier_position(decl->name->pos);
        builtin
    }

    pub unsafe fn visit_external_builtin_declaration(decl: *mut ExternalBuiltinDeclaration) {
        let builtin: *mut Builtin = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, Signature);
            rt::temp!(t_4, OptionalStringBasicString);
            rt::ok!(Self::create_builtin(
                decl as *mut BuiltinDeclaration,
                {
                    <basic_string<i8>>::construct_copy(t.p(), &raw const (*(*decl).base.base.name).value);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_copy(t_2.p(), &raw const (*(*decl).base.base.name).value);
                    t_2.live()
                },
                {
                    rt::ok!(TypeVisitor::make_signature(t_3.p(), decl as *const CallableDeclaration));
                    t_3.live()
                },
                {
                    *t_4.p() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
                    t_4.live()
                },
                optional::<*mut Statement>::from_nullopt_t_nullopt_t_3(NULLOPT)
            ))
        };
        Declarable::set_identifier_position(builtin as *mut Declarable, &raw const (*(*decl).base.base.name).base.pos);
        Declarations::declare::<Builtin>(&raw const (*(*decl).base.base.name).value, builtin);
    }

    pub unsafe fn visit_external_runtime_declaration(decl: *mut ExternalRuntimeDeclaration) {
        rt::local!(signature, Signature);
        rt::ok!(TypeVisitor::make_signature(signature, decl as *const CallableDeclaration));
        let _signature = rt::guard(signature);
        if VectorTypePtrAllocator::empty(&raw const (*signature).parameter_types.types) {
            {
                report_error::<*const [i8; 85], *const [i8; 85]>(rt::literal(
                    b"Missing parameters for runtime function, at least the context parameter is required.\0",
                ));
                return rt::nothing();
            };
        }
        if !(*VectorTypePtrAllocator::index(&raw mut (*signature).parameter_types.types, 0)
            == rt::ok!(TypeOracle::get_context_type())
            || *VectorTypePtrAllocator::index(&raw mut (*signature).parameter_types.types, 0)
                == rt::ok!(TypeOracle::get_no_context_type()))
        {
            {
                report_error_5::<[i8; 111], Type>(rt::literal(b"first parameter to runtime functions has to be the context and have type Context or NoContext, but found type \0"), *VectorTypePtrAllocator::index(&raw mut (*signature).parameter_types.types, 0));
                return rt::nothing();
            };
        }
        if !(((**((*signature).return_type as *const *const TypeVtable)).is_subtype_of)(
            (*signature).return_type,
            rt::ok!(TypeOracle::get_strong_tagged_type()),
        ) || (*signature).return_type == rt::ok!(TypeOracle::get_void_type())
            || (*signature).return_type == rt::ok!(TypeOracle::get_never_type()))
        {
            {
                report_error_5::<[i8; 72], Type>(
                    rt::literal(b"runtime functions can only return strong tagged values, but found type \0"),
                    (*signature).return_type,
                );
                return rt::nothing();
            };
        }
        for parameter_type in rt::values(
            VectorTypePtrAllocator::begin(&raw mut (*signature).parameter_types.types).__i,
            VectorTypePtrAllocator::end(&raw mut (*signature).parameter_types.types).__i,
        ) {
            if !((**(parameter_type as *const *const TypeVtable)).is_subtype_of)(
                parameter_type,
                rt::ok!(TypeOracle::get_strong_tagged_type()),
            ) {
                {
                    report_error_5::<[i8; 74], Type>(
                        rt::literal(b"runtime functions can only take strong tagged parameters, but found type \0"),
                        parameter_type,
                    );
                    return rt::nothing();
                };
            }
        }
        let function: *mut RuntimeFunction =
            rt::ok!(Declarations::declare_runtime_function(&raw const (*(*decl).base.name).value, signature));
        Declarable::set_identifier_position(function as *mut Declarable, &raw const (*(*decl).base.name).base.pos);
        Declarable::set_position(function as *mut Declarable, &raw const (*(decl as *mut AstNode)).pos);
        if GlobalContext::collect_kythe_data() {
            KytheData::add_function_definition(function as *mut Callable);
        }
    }

    pub unsafe fn visit_external_macro_declaration(decl: *mut ExternalMacroDeclaration) {
        let macro_: *mut Macro = {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, Signature);
            rt::temp!(t_3, OptionalStringBasicString);
            rt::ok!(Declarations::declare_macro(
                &raw const (*(*decl).base.base.name).value,
                true,
                {
                    OptionalStringBasicString::construct_from_v_ref(t.p(), &raw mut (*decl).external_assembler_name);
                    t.live()
                },
                {
                    rt::ok!(TypeVisitor::make_signature(t_2.p(), decl as *const CallableDeclaration));
                    t_2.live()
                },
                optional::<*mut Statement>::from_nullopt_t_nullopt_t_3(NULLOPT),
                {
                    OptionalStringBasicString::construct_copy(t_3.p(), &raw const (*decl).base.op);
                    t_3.live()
                },
                true
            ))
        };
        Declarable::set_identifier_position(macro_ as *mut Declarable, &raw const (*(*decl).base.base.name).base.pos);
        Declarable::set_position(macro_ as *mut Declarable, &raw const (*(decl as *mut AstNode)).pos);
        if GlobalContext::collect_kythe_data() {
            KytheData::add_function_definition(macro_ as *mut Callable);
        }
    }

    pub unsafe fn visit_torque_builtin_declaration(decl: *mut TorqueBuiltinDeclaration) {
        rt::local!(signature, Signature);
        rt::ok!(TypeVisitor::make_signature(signature, decl as *const CallableDeclaration));
        let _signature = rt::guard(signature);
        if OptionalStringBasicString::to_bool(&raw const (*decl).use_counter_name)
            && (VectorTypePtrAllocator::empty(Signature::types(signature))
                || (*VectorTypePtrAllocator::index_const(Signature::types(signature), 0)
                    != rt::ok!(TypeOracle::get_native_context_type())
                    && *VectorTypePtrAllocator::index_const(Signature::types(signature), 0)
                        != rt::ok!(TypeOracle::get_context_type())))
        {
            {
                report_error_5::<[i8; 116], Type>(rt::literal(b"@incrementUseCounter requires the builtin's first parameter to be of type Context or NativeContext, but found type \0"), *VectorTypePtrAllocator::index_const(Signature::types(signature), 0));
                return rt::nothing();
            };
        }
        let builtin: *mut Builtin = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, Signature);
            rt::temp!(t_4, OptionalStringBasicString);
            rt::ok!(Self::create_builtin(
                decl as *mut BuiltinDeclaration,
                {
                    <basic_string<i8>>::construct_copy(t.p(), &raw const (*(*decl).base.name).value);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_copy(t_2.p(), &raw const (*(*decl).base.name).value);
                    t_2.live()
                },
                {
                    Signature::construct_copy(t_3.p(), signature);
                    t_3.live()
                },
                {
                    OptionalStringBasicString::construct_copy(t_4.p(), &raw const (*decl).use_counter_name);
                    t_4.live()
                },
                (*decl).body
            ))
        };
        Declarable::set_identifier_position(builtin as *mut Declarable, &raw const (*(*decl).base.name).base.pos);
        Declarable::set_position(builtin as *mut Declarable, &raw const (*(decl as *mut AstNode)).pos);
        if GlobalContext::collect_kythe_data() {
            KytheData::add_function_definition(builtin as *mut Callable);
        }
        Declarations::declare::<Builtin>(&raw const (*(*decl).base.name).value, builtin);
    }

    pub unsafe fn visit_torque_macro_declaration(decl: *mut TorqueMacroDeclaration) {
        let macro_: *mut Macro = {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_3, Signature);
            rt::temp!(t_2, OptionalStringBasicString);
            rt::ok!(Declarations::declare_macro(
                &raw const (*(*decl).base.base.name).value,
                (*decl).export_to_csa,
                {
                    *t.p() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
                    t.live()
                },
                {
                    rt::ok!(TypeVisitor::make_signature(t_3.p(), decl as *const CallableDeclaration));
                    t_3.live()
                },
                (*decl).body,
                {
                    OptionalStringBasicString::construct_copy(t_2.p(), &raw const (*decl).base.op);
                    t_2.live()
                },
                true
            ))
        };
        Declarable::set_identifier_position(macro_ as *mut Declarable, &raw const (*(*decl).base.base.name).base.pos);
        Declarable::set_position(macro_ as *mut Declarable, &raw const (*(decl as *mut AstNode)).pos);
        if (*decl).supports_tsa {
            Macro::set_supports_tsa(macro_, true);
        }
        if GlobalContext::collect_kythe_data() {
            KytheData::add_function_definition(macro_ as *mut Callable);
        }
    }

    pub unsafe fn visit_intrinsic_declaration(decl: *mut IntrinsicDeclaration) {
        {
            rt::temp!(t, Signature);
            rt::ok!(Declarations::declare_intrinsic(&raw const (*(*decl).base.name).value, {
                rt::ok!(TypeVisitor::make_signature(t.p(), decl as *const CallableDeclaration));
                t.live()
            }));
        }
    }

    pub unsafe fn visit_const_declaration(decl: *mut ConstDeclaration) {
        let constant: *mut NamespaceConstant = rt::ok!(Declarations::declare_namespace_constant(
            (*decl).name,
            rt::ok!(TypeVisitor::compute_type((*decl).type_)),
            (*decl).expression
        ));
        if GlobalContext::collect_kythe_data() {
            KytheData::add_constant_definition(constant as *const Value);
        }
    }

    pub unsafe fn visit_specialization_declaration(decl: *mut SpecializationDeclaration) {
        rt::local!(generic_list, VectorGenericCallablePtrAllocator);
        rt::ok!(Declarations::lookup_generic(generic_list, &raw const (*(*decl).base.name).value));
        let _generic_list = rt::guard(generic_list);
        // Find the matching generic specialization based on the concrete parameter
        // list.
        let mut matching_generic: *mut GenericCallable = std::ptr::null_mut::<GenericCallable>();
        rt::local!(signature_with_types, Signature);
        rt::ok!(TypeVisitor::make_signature(signature_with_types, decl as *const CallableDeclaration));
        let _signature_with_types = rt::guard(signature_with_types);
        {
            for generic in rt::values(
                VectorGenericCallablePtrAllocator::begin(generic_list).__i,
                VectorGenericCallablePtrAllocator::end(generic_list).__i,
            ) {
                // This argument inference is just to trigger constraint checking on the
                // generic arguments.
                rt::local!(inference, TypeArgumentInference);
                {
                    rt::temp!(t, VectorTypePtrAllocator);
                    rt::temp!(t_2, VectorTypePtrOptionalAllocator);
                    rt::ok!(GenericCallable::infer_specialization_types(
                        inference,
                        generic,
                        {
                            rt::ok!(TypeVisitor::compute_type_vector(t.p(), &raw const (*decl).generic_parameters));
                            t.live()
                        },
                        {
                            *t_2.p() = VectorTypePtrOptionalAllocator::new();
                            t_2.live()
                        }
                    ));
                }
                let _inference = rt::guard(inference);
                if TypeArgumentInference::has_failed(inference) {
                    continue;
                }
                rt::local!(generic_signature_with_types, Signature);
                {
                    rt::temp!(t, SpecializationKey<GenericCallable>);
                    rt::ok!(Self::make_specialized_signature(generic_signature_with_types, {
                        let v = t.p();
                        (*v).generic = generic;
                        rt::ok!(TypeVisitor::compute_type_vector(
                            &raw mut (*v).specialized_types,
                            &raw const (*decl).generic_parameters
                        ));
                        t.live()
                    }));
                }
                let _generic_signature_with_types = rt::guard(generic_signature_with_types);
                if Signature::has_same_types_as(
                    signature_with_types,
                    generic_signature_with_types,
                    ParameterMode::IgnoreImplicit,
                ) {
                    if !matching_generic.is_null() {
                        rt::local!(stream, basic_stringstream);
                        basic_stringstream::construct(stream);
                        let _stream = rt::guard(stream);
                        print_str(
                            print_generic_callable(
                                print_str(
                                    print_generic_callable(
                                        print_str(
                                            print_identifier(
                                                print_str(
                                                    (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                        as *mut basic_ostream,
                                                    c"specialization of ".as_ptr(),
                                                ),
                                                (*decl).base.name,
                                            ),
                                            c" is ambigous, it matches more than one generic declaration (".as_ptr(),
                                        ),
                                        matching_generic,
                                    ),
                                    c" and ".as_ptr(),
                                ),
                                generic,
                            ),
                            c")".as_ptr(),
                        );
                        {
                            rt::temp!(t, basic_string<i8>);
                            {
                                report_error::<*mut basic_string<i8>, basic_string<i8>>({
                                    basic_stringstream::str(t.p(), stream);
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
            rt::local!(stream, basic_stringstream);
            basic_stringstream::construct(stream);
            let _stream = rt::guard(stream);
            if VectorGenericCallablePtrAllocator::empty(generic_list) {
                print_identifier(
                    print_str(
                        (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"no generic defined with the name ".as_ptr(),
                    ),
                    (*decl).base.name,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    {
                        report_error::<*mut basic_string<i8>, basic_string<i8>>({
                            basic_stringstream::str(t.p(), stream);
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            print_str(
                print_identifier(
                    print_str(
                        (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"specialization of ".as_ptr(),
                    ),
                    (*decl).base.name,
                ),
                c" doesn't match any generic declaration\n".as_ptr(),
            );
            print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"specialization signature:".as_ptr(),
            );
            rt::ok!(print_signature_2(
                print_str(
                    (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"\n  ".as_ptr()
                ),
                signature_with_types
            ));
            print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\ncandidates are:".as_ptr(),
            );
            for generic in rt::values(
                VectorGenericCallablePtrAllocator::begin(generic_list).__i,
                VectorGenericCallablePtrAllocator::end(generic_list).__i,
            ) {
                {
                    rt::temp!(t, SpecializationKey<GenericCallable>);
                    rt::temp!(t_2, Signature);
                    rt::ok!(print_signature_2(
                        print_str(
                            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c"\n  ".as_ptr()
                        ),
                        {
                            rt::ok!(Self::make_specialized_signature(t_2.p(), {
                                let v = t.p();
                                (*v).generic = generic;
                                rt::ok!(TypeVisitor::compute_type_vector(
                                    &raw mut (*v).specialized_types,
                                    &raw const (*decl).generic_parameters
                                ));
                                t.live()
                            }));
                            t_2.live()
                        }
                    ));
                }
            }
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t.p(), stream);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::add_definition(
                (*(*decl).base.name).base.pos,
                Declarable::identifier_position(matching_generic as *const Declarable),
            );
        }
        let generic_declaration: *mut CallableDeclaration =
            GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::declaration(
                matching_generic as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
            );
        {
            rt::temp!(t, SpecializationKey<GenericCallable>);
            rt::ok!(Self::specialize(
                {
                    let v = t.p();
                    (*v).generic = matching_generic;
                    rt::ok!(TypeVisitor::compute_type_vector(
                        &raw mut (*v).specialized_types,
                        &raw const (*decl).generic_parameters
                    ));
                    t.live()
                },
                generic_declaration,
                optional::<*const SpecializationDeclaration>::from_v_specialization_declaration(decl),
                optional::<*mut Statement>::from_v_ref((*decl).body),
                (*(decl as *mut AstNode)).pos
            ));
        }
    }

    pub unsafe fn visit_extern_const_declaration(decl: *mut ExternConstDeclaration) {
        let type_: *const Type = rt::ok!(TypeVisitor::compute_type((*decl).type_));
        if !((**(type_ as *const *const TypeVtable)).is_constexpr)(type_) {
            rt::local!(stream, basic_stringstream);
            basic_stringstream::construct(stream);
            let _stream = rt::guard(stream);
            print_str(
                rt::ok!(print_type(
                    print_str(
                        (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"extern constants must have constexpr type, but found: \"".as_ptr()
                    ),
                    type_
                )),
                c"\"\n".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t.p(), stream);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        let constant: *mut ExternConstant = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(Declarations::declare_extern_constant((*decl).name, type_, {
                <basic_string<i8>>::construct_copy(t.p(), &raw const (*decl).literal);
                t.live()
            }))
        };
        if GlobalContext::collect_kythe_data() {
            KytheData::add_constant_definition(constant as *const Value);
        }
    }

    pub unsafe fn visit_cpp_include_declaration(decl: *mut CppIncludeDeclaration) {
        {
            rt::temp!(t, basic_string<i8>);
            GlobalContext::add_cpp_include(
                {
                    <basic_string<i8>>::construct_copy(t.p(), &raw const (*decl).include_path);
                    t.live()
                },
                (*decl).include_selector,
            );
        }
    }

    pub unsafe fn declare_specialized_types(key: *const SpecializationKey<GenericCallable>) {
        let mut i: usize = 0;
        let generic_parameter_count: usize = VectorGenericParameter::size(GenericDeclarableVtable::<
            *mut Callable,
            *mut GenericCallableDeclaration,
        >::generic_parameters(
            (*key).generic as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
        ));
        if generic_parameter_count != VectorTypePtrAllocator::size(&raw const (*key).specialized_types) {
            rt::local!(stream, basic_stringstream);
            basic_stringstream::construct(stream);
            let _stream = rt::guard(stream);
            basic_ostream::shl_usize(
                print_str(
                    basic_ostream::shl_usize(
                        print_str(
                            print_string(
                                print_str(
                                    (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                        as *mut basic_ostream,
                                    c"Wrong generic argument count for specialization of \"".as_ptr(),
                                ),
                                GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::name(
                                    (*key).generic
                                        as *const GenericDeclarableVtable<
                                            *mut Callable,
                                            *mut GenericCallableDeclaration,
                                        >,
                                ),
                            ),
                            c"\", expected: ".as_ptr(),
                        ),
                        generic_parameter_count,
                    ),
                    c", actual: ".as_ptr(),
                ),
                VectorTypePtrAllocator::size(&raw const (*key).specialized_types),
            );
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t.p(), stream);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        for type_ in rt::values(
            VectorTypePtrAllocator::begin_const(&raw const (*key).specialized_types).__i,
            VectorTypePtrAllocator::end_const(&raw const (*key).specialized_types).__i,
        ) {
            let generic_type_name = (*VectorGenericParameter::index_const(
                GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::generic_parameters(
                    (*key).generic as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
                ),
                i,
            ))
            .name;
            i = i.wrapping_add(1);
            let alias: *mut TypeAlias = rt::ok!(Declarations::declare_type(generic_type_name, type_));
            Declarable::set_is_user_defined(alias as *mut Declarable, false);
        }
    }

    pub unsafe fn make_specialized_signature(ret: *mut Signature, key: *const SpecializationKey<GenericCallable>) {
        rt::local!(generic_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_6(
            generic_scope,
            Declarable::parent_scope((*key).generic as *const Declarable),
        );
        let _generic_scope = rt::guard(generic_scope);
        // Create a temporary fake-namespace just to temporarily declare the
        // specialization aliases for the generic types to create a signature.
        rt::local!(tmp_namespace, Namespace);
        {
            rt::temp!(t, basic_string<i8>);
            Namespace::construct(tmp_namespace, {
                <basic_string<i8>>::construct_with_s(t.p(), c"_tmp".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        let _tmp_namespace = rt::guard(tmp_namespace);
        rt::local!(tmp_namespace_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_5::<Namespace>(
            tmp_namespace_scope,
            tmp_namespace,
        );
        let _tmp_namespace_scope = rt::guard(tmp_namespace_scope);
        rt::ok!(Self::declare_specialized_types(key));
        rt::ok!(TypeVisitor::make_signature(
            ret,
            GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::declaration(
                (*key).generic as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>
            )
        ));
    }

    pub unsafe fn specialize_implicit(key: *const SpecializationKey<GenericCallable>) -> *mut Callable {
        let body: optional<*mut Statement> = GenericCallable::callable_body((*key).generic);
        if !body.to_bool()
            && IntrinsicDeclaration::dynamic_cast(GenericDeclarableVtable::<
                *mut Callable,
                *mut GenericCallableDeclaration,
            >::declaration(
                (*key).generic as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
            ) as *mut AstNode)
            .is_null()
        {
            {
                report_error_i8::<
                    27,
                    *const basic_string<i8>,
                    14,
                    VectorTypePtrAllocator,
                    15,
                    *mut SourcePosition,
                    SourcePosition,
                >(
                    rt::literal(b"missing specialization of \0"),
                    GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::name(
                        (*key).generic
                            as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
                    ),
                    rt::literal(b" with types <\0"),
                    &raw const (*key).specialized_types,
                    rt::literal(b"> declared at \0"),
                    &mut Declarable::position((*key).generic as *const Declarable),
                );
                return rt::nothing();
            };
        }
        rt::local!(requester, SpecializationRequester);
        {
            rt::temp!(t, basic_string<i8>);
            SpecializationRequester::construct(
                requester,
                *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
                *ContextualVariable::<CurrentScope, *mut Scope>::get(),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
            );
        }
        let _requester = rt::guard(requester);
        rt::local!(generic_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_6(
            generic_scope,
            Declarable::parent_scope((*key).generic as *const Declarable),
        );
        let _generic_scope = rt::guard(generic_scope);
        let result: *mut Callable = rt::ok!(Self::specialize(
            key,
            GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::declaration(
                (*key).generic as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>
            ),
            optional::<*const SpecializationDeclaration>::from_nullopt_t_nullopt_t_2(NULLOPT),
            body,
            *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()
        ));
        Declarable::set_is_user_defined(result as *mut Declarable, false);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*requester).name, Callable::readable_name(result));
        Scope::set_specialization_requester(result as *mut Scope, requester);
        rt::local!(callable_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_5::<Callable>(callable_scope, result);
        let _callable_scope = rt::guard(callable_scope);
        rt::ok!(Self::declare_specialized_types(key));
        result
    }

    pub unsafe fn specialize(
        key: *const SpecializationKey<GenericCallable>,
        declaration: *mut CallableDeclaration,
        mut explicit_specialization: optional<*const SpecializationDeclaration>,
        mut body: optional<*mut Statement>,
        mut position: SourcePosition,
    ) -> *mut Callable {
        rt::local!(pos_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(pos_scope, &raw mut position);
        let _pos_scope = rt::guard(pos_scope);
        let generic_parameter_count: usize = VectorGenericParameter::size(GenericDeclarableVtable::<
            *mut Callable,
            *mut GenericCallableDeclaration,
        >::generic_parameters(
            (*key).generic as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
        ));
        if generic_parameter_count != VectorTypePtrAllocator::size(&raw const (*key).specialized_types) {
            rt::local!(stream, basic_stringstream);
            basic_stringstream::construct(stream);
            let _stream = rt::guard(stream);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(
                            print_identifier(
                                print_str(
                                    print_string(
                                        print_str(
                                            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                as *mut basic_ostream,
                                            c"number of template parameters (".as_ptr(),
                                        ),
                                        {
                                            to_string_usize(
                                                t.p(),
                                                VectorTypePtrAllocator::size(&raw const (*key).specialized_types),
                                            );
                                            t.live()
                                        },
                                    ),
                                    c") to intantiation of generic ".as_ptr(),
                                ),
                                (*declaration).name,
                            ),
                            c" doesnt match the generic's declaration (".as_ptr(),
                        ),
                        {
                            to_string_usize(t_2.p(), generic_parameter_count);
                            t_2.live()
                        },
                    ),
                    c")".as_ptr(),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t.p(), stream);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        if GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::get_specialization(
            (*key).generic as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
            &raw const (*key).specialized_types,
        )
        .to_bool()
        {
            {
                report_error_i8_3::<36, *const basic_string<i8>, 14, VectorTypePtrAllocator>(
                    rt::literal(b"cannot redeclare specialization of \0"),
                    GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::name(
                        (*key).generic
                            as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
                    ),
                    rt::literal(b" with types <\0"),
                    &raw const (*key).specialized_types,
                    rt::literal(b">\0"),
                );
                return rt::nothing();
            };
        }
        rt::local!(type_signature, Signature);
        if explicit_specialization.to_bool() {
            rt::ok!(TypeVisitor::make_signature(
                type_signature,
                *optional::<*const SpecializationDeclaration>::deref_mut(&raw mut explicit_specialization)
                    as *const CallableDeclaration
            ));
        } else {
            rt::ok!(Self::make_specialized_signature(type_signature, key));
        }
        let _type_signature = rt::guard(type_signature);
        rt::local!(generated_name, basic_string<i8>);
        rt::ok!(Declarations::get_generated_callable_name(
            generated_name,
            &raw const (*(*declaration).name).value,
            &raw const (*key).specialized_types
        ));
        let _generated_name = rt::guard(generated_name);
        rt::local!(readable_name, basic_stringstream);
        basic_stringstream::construct(readable_name);
        let _readable_name = rt::guard(readable_name);
        print_str(
            print_string(
                (readable_name as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                &raw const (*(*declaration).name).value,
            ),
            c"<".as_ptr(),
        );
        let mut first = true;
        {
            for t in rt::values(
                VectorTypePtrAllocator::begin_const(&raw const (*key).specialized_types).__i,
                VectorTypePtrAllocator::end_const(&raw const (*key).specialized_types).__i,
            ) {
                if !first {
                    print_str(
                        (readable_name as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c", ".as_ptr(),
                    );
                }
                rt::ok!(print_type(
                    (readable_name as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    t
                ));
                first = false;
            }
        }
        print_str(
            (readable_name as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c">".as_ptr(),
        );
        let callable: *mut Callable = if !MacroDeclaration::dynamic_cast(declaration as *mut AstNode).is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, Signature);
                rt::ok!(Declarations::create_torque_macro(
                    {
                        <basic_string<i8>>::construct_copy(t.p(), generated_name);
                        t.live()
                    },
                    {
                        basic_stringstream::str(t_2.p(), readable_name);
                        t_2.live()
                    },
                    false,
                    {
                        Signature::construct_copy(t_3.p(), type_signature);
                        t_3.live()
                    },
                    optional::<*mut Statement>::from_v_ref(*optional::<*mut Statement>::deref_mut(&raw mut body)),
                    true
                )) as *mut Callable
            }
        } else if !IntrinsicDeclaration::dynamic_cast(declaration as *mut AstNode).is_null() {
            rt::ok!(Declarations::create_intrinsic(&raw const (*(*declaration).name).value, type_signature))
                as *mut Callable
        } else {
            let builtin: *mut BuiltinDeclaration = BuiltinDeclaration::cast(declaration as *mut AstNode);
            rt::scoped!(OptionalStringBasicString, use_counter_name = OptionalStringBasicString::new());
            let torque_builtin: *mut TorqueBuiltinDeclaration =
                TorqueBuiltinDeclaration::dynamic_cast(builtin as *mut AstNode);
            if !torque_builtin.is_null() {
                OptionalStringBasicString::assign_optional_string(
                    &raw mut use_counter_name,
                    &raw const (*torque_builtin).use_counter_name,
                );
            } else {
                OptionalStringBasicString::assign(&raw mut use_counter_name, NULLOPT);
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, Signature);
                rt::temp!(t_4, OptionalStringBasicString);
                rt::ok!(Self::create_builtin(
                    builtin,
                    {
                        GlobalContext::make_unique_name(t.p(), generated_name);
                        t.live()
                    },
                    {
                        basic_stringstream::str(t_2.p(), readable_name);
                        t_2.live()
                    },
                    {
                        Signature::construct_copy(t_3.p(), type_signature);
                        t_3.live()
                    },
                    {
                        OptionalStringBasicString::construct_copy(t_4.p(), &raw const use_counter_name);
                        t_4.live()
                    },
                    optional::<*mut Statement>::from_v_ref(*optional::<*mut Statement>::deref_mut(&raw mut body))
                )) as *mut Callable
            }
        };
        Declarable::set_identifier_position(
            callable as *mut Declarable,
            if explicit_specialization.to_bool() {
                &raw mut (*(**optional::<*const SpecializationDeclaration>::deref_mut(
                    &raw mut explicit_specialization,
                ))
                .base
                .name)
                    .base
                    .pos
            } else {
                &raw mut (*(*declaration).name).base.pos
            },
        );
        if GlobalContext::collect_kythe_data() && Intrinsic::dynamic_cast(callable as *mut Declarable).is_null() {
            KytheData::add_function_definition(callable);
        }
        rt::ok!(GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::add_specialization(
            (*key).generic as *mut GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
            &raw const (*key).specialized_types,
            callable
        ));
        callable
    }
}

impl PredeclarationVisitor {
    pub unsafe fn resolve_predeclarations() {
        let all_declarables: *const VectorDeclarableUniquePtrAllocator = GlobalContext::all_declarables();
        let mut i: usize = 0;
        while i < VectorDeclarableUniquePtrAllocator::size(all_declarables) {
            let declarable: *mut Declarable =
                (*VectorDeclarableUniquePtrAllocator::index_const(all_declarables, i)).get();
            let alias = TypeAlias::dynamic_cast(declarable) as *const TypeAlias;
            if !alias.is_null() {
                rt::local!(scope_activator, ContextualVariableScope<CurrentScope, *mut Scope>);
                ContextualVariableScope::<CurrentScope, *mut Scope>::construct_6(
                    scope_activator,
                    Declarable::parent_scope(alias as *const Declarable),
                );
                let _scope_activator = rt::guard(scope_activator);
                rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                    position_activator,
                    &mut Declarable::position(alias as *const Declarable),
                );
                let _position_activator = rt::guard(position_activator);
                rt::ok!(TypeAlias::resolve(alias));
            }
            i += 1;
        }
    }
}
