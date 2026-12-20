// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/declaration-visitor.cc, src/torque/declaration-visitor.h

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_string;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::logging::{FatalNoSecurityImpact, kUnimplementedCodeMessage};
use crate::src::torque::ast::{
    AbstractTypeDeclaration, Ast, AstNode, BitFieldStructDeclaration, BuiltinDeclaration, CallableDeclaration,
    ClassDeclaration, ConstDeclaration, CppIncludeDeclaration, Declaration, ExternConstDeclaration,
    ExternalBuiltinDeclaration, ExternalMacroDeclaration, ExternalRuntimeDeclaration, GenericCallableDeclaration,
    GenericTypeDeclaration, IntrinsicDeclaration, MacroDeclaration, NamespaceDeclaration, SpecializationDeclaration,
    StructDeclaration, TorqueBuiltinDeclaration, TorqueMacroDeclaration, TypeAliasDeclaration, TypeDeclaration,
    ast_node_kind, op_shl,
};
use crate::src::torque::copies::lib::__optional::optional::{optional_3c68, optional_Statement_ptr};
use crate::src::torque::copies::lib::__vector::vector::{
    GenericParameters, vector_Declarable_ptr, vector_Declaration_ptr, vector_GenericCallable_ptr,
    vector_Identifier_ptr, vector_Namespace_ptr, vector_TypeExpression_ptr, vector_const_Type_ptr,
    vector_optional_const_Type_ptr, vector_unique_ptr_Declarable,
};
use crate::src::torque::copies::src::base::contextual::{
    ContextualVariable_CurrentScope_Scope_ptr, ContextualVariable_CurrentScope_Scope_ptr_Scope,
    ContextualVariable_e4cb, ContextualVariable_e4cb_Scope,
};
use crate::src::torque::copies::src::base::flags::Flags_Flag_i32;
use crate::src::torque::declarable::{
    Builtin, Builtin_Kind, Callable, Declarable, ExternConstant, GenericCallable, GenericDeclarable_Callable_ptr_6e9c,
    Intrinsic, Macro, Namespace, QualifiedName, Scope, SpecializationRequester, TypeAlias, Value, builtin_flag,
    op_shl_GenericCallable_ref,
};
use crate::src::torque::declarations::{Declarations, FilterDeclarables_Namespace};
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::kythe_data::KytheData;
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::SourcePosition;
use crate::src::torque::type_inference::TypeArgumentInference;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::type_visitor::TypeVisitor;
use crate::src::torque::types::{
    Signature, SpecializationKey_GenericCallable, Type, Type_vtable, op_shl_Signature_ref, parameter_mode,
};
use crate::src::torque::utils::{
    Error_i8_array_ref_05e5, Error_i8_array_ref_1cbd, Error_i8_array_ref_1f99, Error_i8_array_ref_6f2b, MessageBuilder,
    ReportError_i8_array_ref_66da, ReportError_i8_array_ref_7f49, ReportError_string,
    torque_Error_i8_array_ref_i8_array_ref_80_0ae3a, torque_Error_i8_array_ref_i8_array_ref_80_4779a,
    torque_Error_i8_array_ref_i8_array_ref_80_9383d,
    torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_024da,
    torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_7dc0c,
    torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_aea4f,
    torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_f983b,
    torque_ReportError_i8_array_ref_i8_array_ref_95_0ed79,
};
use crate::third_party::libc__::src::src::string::to_string_usize;

pub unsafe fn GetOrCreateNamespace(name: *const string) -> *mut Namespace {
    let mut existing_namespaces = rt::room!(vector_Namespace_ptr);
    {
        rt::temp!(t_3, string);
        rt::temp!(t_2, QualifiedName);
        rt::temp!(t_1, vector_Declarable_ptr);
        FilterDeclarables_Namespace(&raw mut existing_namespaces, {
            rt::ok!(Declarations::TryLookupShallow(t_1.p(), {
                QualifiedName::ctor(t_2.p(), {
                    string::__Cr_ctor_string_ref_366d5(t_3.p(), name);
                    t_3.live()
                });
                t_2.live()
            }));
            t_1.live()
        });
    }
    let _existing_namespaces = rt::guard(&raw mut existing_namespaces);
    if vector_Namespace_ptr::empty(&raw const existing_namespaces) {
        return Declarations::DeclareNamespace(name);
    }
    *vector_Namespace_ptr::front(&raw mut existing_namespaces)
}

impl PredeclarationVisitor {
    pub unsafe fn Predeclare_Declaration_ptr(decl: *mut Declaration) {
        let mut scope = rt::room!(ContextualVariable_e4cb_Scope);
        ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
            &raw mut scope,
            &raw mut (*decl).base.pos,
        );
        let _scope = rt::guard(&raw mut scope);
        match (*decl).base.kind {
            ast_node_kind::kAbstractTypeDeclaration => {
                rt::ok!(Self::Predeclare_TypeDeclaration_ptr(
                    AbstractTypeDeclaration::cast(decl as *mut AstNode) as *mut TypeDeclaration
                ));
            }
            ast_node_kind::kTypeAliasDeclaration => {
                rt::ok!(Self::Predeclare_TypeDeclaration_ptr(
                    TypeAliasDeclaration::cast(decl as *mut AstNode) as *mut TypeDeclaration
                ));
            }
            ast_node_kind::kBitFieldStructDeclaration => {
                rt::ok!(Self::Predeclare_TypeDeclaration_ptr(
                    BitFieldStructDeclaration::cast(decl as *mut AstNode) as *mut TypeDeclaration
                ));
            }
            ast_node_kind::kClassDeclaration => {
                rt::ok!(Self::Predeclare_TypeDeclaration_ptr(
                    ClassDeclaration::cast(decl as *mut AstNode) as *mut TypeDeclaration
                ));
            }
            ast_node_kind::kStructDeclaration => {
                rt::ok!(Self::Predeclare_StructDeclaration_ptr(StructDeclaration::cast(decl as *mut AstNode)));
            }
            ast_node_kind::kNamespaceDeclaration => {
                rt::ok!(Self::Predeclare_NamespaceDeclaration_ptr(NamespaceDeclaration::cast(decl as *mut AstNode)));
            }
            ast_node_kind::kGenericCallableDeclaration => {
                Self::Predeclare_GenericCallableDeclaration_ptr(GenericCallableDeclaration::cast(decl as *mut AstNode));
            }
            ast_node_kind::kGenericTypeDeclaration => {
                Self::Predeclare_GenericTypeDeclaration_ptr(GenericTypeDeclaration::cast(decl as *mut AstNode));
            }
            _ => {
                // Only processes type declaration nodes, namespaces and generics.
            }
        }
    }
}

impl DeclarationVisitor {
    pub unsafe fn Visit_Declaration_ptr(decl: *mut Declaration) {
        let mut scope = rt::room!(ContextualVariable_e4cb_Scope);
        ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
            &raw mut scope,
            &raw mut (*decl).base.pos,
        );
        let _scope = rt::guard(&raw mut scope);
        match (*decl).base.kind {
            ast_node_kind::kAbstractTypeDeclaration => {
                rt::ok!(Self::Visit_TypeDeclaration_ptr(
                    AbstractTypeDeclaration::cast(decl as *mut AstNode) as *mut TypeDeclaration
                ));
            }
            ast_node_kind::kTypeAliasDeclaration => {
                rt::ok!(Self::Visit_TypeDeclaration_ptr(
                    TypeAliasDeclaration::cast(decl as *mut AstNode) as *mut TypeDeclaration
                ));
            }
            ast_node_kind::kBitFieldStructDeclaration => {
                rt::ok!(Self::Visit_TypeDeclaration_ptr(
                    BitFieldStructDeclaration::cast(decl as *mut AstNode) as *mut TypeDeclaration
                ));
            }
            ast_node_kind::kClassDeclaration => {
                rt::ok!(Self::Visit_TypeDeclaration_ptr(
                    ClassDeclaration::cast(decl as *mut AstNode) as *mut TypeDeclaration
                ));
            }
            ast_node_kind::kStructDeclaration => {
                rt::ok!(Self::Visit_StructDeclaration_ptr(StructDeclaration::cast(decl as *mut AstNode)));
            }
            ast_node_kind::kGenericCallableDeclaration => {}
            ast_node_kind::kGenericTypeDeclaration => {}
            ast_node_kind::kSpecializationDeclaration => {
                rt::ok!(Self::Visit_SpecializationDeclaration_ptr(SpecializationDeclaration::cast(
                    decl as *mut AstNode
                )));
            }
            ast_node_kind::kExternConstDeclaration => {
                rt::ok!(Self::Visit_ExternConstDeclaration_ptr(ExternConstDeclaration::cast(decl as *mut AstNode)));
            }
            ast_node_kind::kNamespaceDeclaration => {
                rt::ok!(Self::Visit_NamespaceDeclaration_ptr(NamespaceDeclaration::cast(decl as *mut AstNode)));
            }
            ast_node_kind::kConstDeclaration => {
                rt::ok!(Self::Visit_ConstDeclaration_ptr(ConstDeclaration::cast(decl as *mut AstNode)));
            }
            ast_node_kind::kCppIncludeDeclaration => {
                Self::Visit_CppIncludeDeclaration_ptr(CppIncludeDeclaration::cast(decl as *mut AstNode));
            }
            ast_node_kind::kTorqueMacroDeclaration => {
                rt::ok!(Self::Visit_TorqueMacroDeclaration_ptr(TorqueMacroDeclaration::cast(decl as *mut AstNode)));
            }
            ast_node_kind::kTorqueBuiltinDeclaration => {
                rt::ok!(Self::Visit_TorqueBuiltinDeclaration_ptr(TorqueBuiltinDeclaration::cast(decl as *mut AstNode)));
            }
            ast_node_kind::kExternalMacroDeclaration => {
                rt::ok!(Self::Visit_ExternalMacroDeclaration_ptr(ExternalMacroDeclaration::cast(decl as *mut AstNode)));
            }
            ast_node_kind::kExternalBuiltinDeclaration => {
                rt::ok!(Self::Visit_ExternalBuiltinDeclaration_ptr(ExternalBuiltinDeclaration::cast(
                    decl as *mut AstNode
                )));
            }
            ast_node_kind::kExternalRuntimeDeclaration => {
                rt::ok!(Self::Visit_ExternalRuntimeDeclaration_ptr(ExternalRuntimeDeclaration::cast(
                    decl as *mut AstNode
                )));
            }
            ast_node_kind::kIntrinsicDeclaration => {
                rt::ok!(Self::Visit_IntrinsicDeclaration_ptr(IntrinsicDeclaration::cast(decl as *mut AstNode)));
            }
            _ => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
        }
    }

    pub unsafe fn CreateBuiltin(
        decl: *mut BuiltinDeclaration,
        external_name: *mut string,
        readable_name: *mut string,
        signature: *mut Signature,
        use_counter_name: *mut optional_string,
        body: optional_Statement_ptr,
    ) -> *mut Builtin {
        let javascript = (*decl).javascript_linkage;
        let varargs = (*decl).base.parameters.has_varargs;
        let kind: Builtin_Kind = if !javascript {
            Builtin::kStub
        } else if varargs {
            Builtin::kVarArgsJavaScript
        } else {
            Builtin::kFixedArgsJavaScript
        };
        let mut has_custom_interface_descriptor: bool = false;
        let mut supports_tsa: bool = false;
        if (*(decl as *mut AstNode)).kind == ast_node_kind::kTorqueBuiltinDeclaration {
            has_custom_interface_descriptor =
                (*(decl as *mut TorqueBuiltinDeclaration)).has_custom_interface_descriptor;
            supports_tsa = (*(decl as *mut TorqueBuiltinDeclaration)).supports_tsa;
        }
        if varargs && !javascript {
            {
                rt::temp!(t_1, MessageBuilder);
                Error_i8_array_ref_05e5(
                    t_1.p(),
                    c"Rest parameters require ".as_ptr() as *const [i8; 25],
                    &raw mut (*decl).base.name,
                    c" to be a JavaScript builtin".as_ptr() as *const [i8; 28],
                );
                t_1.live()
            };
        }
        if javascript {
            if !((**((*signature).return_type as *const *const Type_vtable)).IsSubtypeOf)(
                (*signature).return_type,
                rt::ok!(TypeOracle::GetJSAnyType()),
            ) {
                {
                    rt::temp!(t_2, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            torque_Error_i8_array_ref_i8_array_ref_80_0ae3a(
                                t_2.p(),
                                c"Return type of JavaScript-linkage builtins has to be JSAny.".as_ptr()
                                    as *const [i8; 60],
                            );
                            t_2.live()
                        },
                        (*(*decl).base.return_type).base.pos,
                    )
                };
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
            // builtins will emit CSA::CallJSBuiltin and CSA::TailCallJSBuiltin calls
            // which will validate the parameter types at C++ compile time.
            if (*(decl as *mut AstNode)).kind != ast_node_kind::kExternalBuiltinDeclaration {
                let mut i = (*signature).implicit_count;
                while i < vector_const_Type_ptr::size(&raw const (*signature).parameter_types.types) {
                    let parameter_type =
                        *vector_const_Type_ptr::op_index(&raw mut (*signature).parameter_types.types, i);
                    let this_3 = rt::ok!(TypeOracle::GetJSAnyType());
                    if !((**(this_3 as *const *const Type_vtable)).IsSubtypeOf)(this_3, parameter_type) {
                        {
                            rt::temp!(t_4, MessageBuilder);
                            MessageBuilder::Position(
                                {
                                    torque_Error_i8_array_ref_i8_array_ref_80_4779a(
                                        t_4.p(),
                                        c"Parameters of JavaScript-linkage builtins have to be a supertype of JSAny."
                                            .as_ptr() as *const [i8; 75],
                                    );
                                    t_4.live()
                                },
                                (**vector_TypeExpression_ptr::op_index(&raw mut (*decl).base.parameters.types, i))
                                    .base
                                    .pos,
                            )
                        };
                    }
                    i = i.wrapping_add(1);
                }
            }
        }
        let mut i: usize = 0;
        while i < vector_const_Type_ptr::size(Signature::types(signature)) {
            let parameter_type = *vector_const_Type_ptr::op_index_const(Signature::types(signature), i);
            if Type::StructSupertype(parameter_type).to_bool() {
                {
                    rt::temp!(t_5, MessageBuilder);
                    rt::ok!(Error_i8_array_ref_1cbd(
                        t_5.p(),
                        c"Builtin do not support structs as arguments, but argument ".as_ptr() as *const [i8; 59],
                        vector_Identifier_ptr::op_index(&raw mut (*signature).parameter_names, i),
                        c" has type ".as_ptr() as *const [i8; 11],
                        *vector_const_Type_ptr::op_index_const(Signature::types(signature), i),
                        c".".as_ptr() as *const [i8; 2]
                    ));
                    t_5.live()
                };
            }
            if Type::IsFloat32(parameter_type) || Type::IsFloat64(parameter_type) {
                if !has_custom_interface_descriptor {
                    {
                        rt::temp!(t_6, MessageBuilder);
                        rt::ok!(Error_i8_array_ref_1f99(t_6.p(), c"Builtin ".as_ptr() as *const [i8; 9], external_name, c" needs a custom interface descriptor, because it uses type ".as_ptr() as *const [i8; 60], parameter_type, c" for argument ".as_ptr() as *const [i8; 15], vector_Identifier_ptr::op_index(&raw mut (*signature).parameter_names, i), c". One reason being that the default descriptor defines xmm0 to be the first floating point argument register, which is current used as scratch on ia32 and cannot be allocated.".as_ptr() as *const [i8; 176]));
                        t_6.live()
                    };
                }
            }
            i = i.wrapping_add(1);
        }
        if Type::StructSupertype((*signature).return_type).to_bool() && javascript {
            {
                rt::temp!(t_7, MessageBuilder);
                rt::ok!(Error_i8_array_ref_6f2b(
                    t_7.p(),
                    c"Builtins with JS linkage cannot return structs, but the return type is ".as_ptr()
                        as *const [i8; 72],
                    (*signature).return_type,
                    c".".as_ptr() as *const [i8; 2]
                ));
                t_7.live()
            };
        }
        if (*signature).return_type == rt::ok!(TypeOracle::GetVoidType()) {
            {
                rt::temp!(t_8, MessageBuilder);
                torque_Error_i8_array_ref_i8_array_ref_80_9383d(
                    t_8.p(),
                    c"Builtins cannot have return type void.".as_ptr() as *const [i8; 39],
                );
                t_8.live()
            };
        }
        let mut flags = Flags_Flag_i32::new_Flag(builtin_flag::kNone);
        if has_custom_interface_descriptor {
            Flags_Flag_i32::op_or_assign(&raw mut flags, builtin_flag::kCustomInterfaceDescriptor);
        }
        if supports_tsa {
            Flags_Flag_i32::op_or_assign(&raw mut flags, builtin_flag::kSupportsTSA);
        }
        let builtin: *mut Builtin = {
            rt::temp!(t_9, string);
            rt::temp!(t_10, string);
            rt::large_temp!(t_11, Signature);
            rt::temp!(t_12, optional_string);
            Declarations::CreateBuiltin(
                {
                    string::__Cr_ctor_string_ref_c350e(t_9.p(), external_name);
                    t_9.live()
                },
                {
                    string::__Cr_ctor_string_ref_c350e(t_10.p(), readable_name);
                    t_10.live()
                },
                kind,
                flags,
                {
                    Signature::torque_ctor_Signature_ref_a6f5d(t_11.p(), signature);
                    t_11.live()
                },
                {
                    optional_string::__Cr_ctor_optional_string_ref_aba3b(t_12.p(), use_counter_name);
                    t_12.live()
                },
                body,
            )
        };
        // TODO(v8:12261): Recheck this.
        // builtin->SetIdentifierPosition(decl->name->pos);
        builtin
    }

    pub unsafe fn Visit_ExternalBuiltinDeclaration_ptr(decl: *mut ExternalBuiltinDeclaration) {
        let builtin: *mut Builtin = {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::large_temp!(t_3, Signature);
            rt::temp!(t_4, optional_string);
            rt::ok!(Self::CreateBuiltin(
                decl as *mut BuiltinDeclaration,
                {
                    string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*(*decl).base.base.name).value);
                    t_1.live()
                },
                {
                    string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const (*(*decl).base.base.name).value);
                    t_2.live()
                },
                {
                    rt::ok!(TypeVisitor::MakeSignature(t_3.p(), decl as *const CallableDeclaration));
                    t_3.live()
                },
                {
                    *t_4.p() = optional_string::__Cr_new_nullopt_t_8e6df(nullopt);
                    t_4.live()
                },
                optional_Statement_ptr::new_nullopt_t(nullopt)
            ))
        };
        Declarable::SetIdentifierPosition(builtin as *mut Declarable, &raw const (*(*decl).base.base.name).base.pos);
        Declarations::Declare_Builtin(&raw const (*(*decl).base.base.name).value, builtin);
    }

    pub unsafe fn Visit_ExternalRuntimeDeclaration_ptr(decl: *mut ExternalRuntimeDeclaration) {
        rt::large!(signature, Signature);
        rt::ok!(TypeVisitor::MakeSignature(signature, decl as *const CallableDeclaration));
        let _signature = rt::guard(signature);
        if vector_const_Type_ptr::empty(&raw const (*signature).parameter_types.types) {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_0ed79(
                    c"Missing parameters for runtime function, at least the context parameter is required.".as_ptr()
                        as *const [i8; 85],
                );
                return rt::nothing();
            };
        }
        if !(*vector_const_Type_ptr::op_index(&raw mut (*signature).parameter_types.types, 0)
            == rt::ok!(TypeOracle::GetContextType())
            || *vector_const_Type_ptr::op_index(&raw mut (*signature).parameter_types.types, 0)
                == rt::ok!(TypeOracle::GetNoContextType()))
        {
            {
                torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_7dc0c(c"first parameter to runtime functions has to be the context and have type Context or NoContext, but found type ".as_ptr() as *const [i8; 111], *vector_const_Type_ptr::op_index(&raw mut (*signature).parameter_types.types, 0));
                return rt::nothing();
            };
        }
        if !(((**((*signature).return_type as *const *const Type_vtable)).IsSubtypeOf)(
            (*signature).return_type,
            rt::ok!(TypeOracle::GetStrongTaggedType()),
        ) || (*signature).return_type == rt::ok!(TypeOracle::GetVoidType())
            || (*signature).return_type == rt::ok!(TypeOracle::GetNeverType()))
        {
            {
                torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_aea4f(
                    c"runtime functions can only return strong tagged values, but found type ".as_ptr()
                        as *const [i8; 72],
                    (*signature).return_type,
                );
                return rt::nothing();
            };
        }
        for parameter_type in rt::values(
            vector_const_Type_ptr::begin(&raw mut (*signature).parameter_types.types).__i_,
            vector_const_Type_ptr::end(&raw mut (*signature).parameter_types.types).__i_,
        ) {
            if !((**(parameter_type as *const *const Type_vtable)).IsSubtypeOf)(
                parameter_type,
                rt::ok!(TypeOracle::GetStrongTaggedType()),
            ) {
                {
                    torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_024da(
                        c"runtime functions can only take strong tagged parameters, but found type ".as_ptr()
                            as *const [i8; 74],
                        parameter_type,
                    );
                    return rt::nothing();
                };
            }
        }
        let function = rt::ok!(Declarations::DeclareRuntimeFunction(&raw const (*(*decl).base.name).value, signature));
        Declarable::SetIdentifierPosition(function as *mut Declarable, &raw const (*(*decl).base.name).base.pos);
        Declarable::SetPosition(function as *mut Declarable, &raw const (*(decl as *mut AstNode)).pos);
        if GlobalContext::collect_kythe_data() {
            KytheData::AddFunctionDefinition(function as *mut Callable);
        }
    }

    pub unsafe fn Visit_ExternalMacroDeclaration_ptr(decl: *mut ExternalMacroDeclaration) {
        let macro_: *mut Macro = {
            rt::temp!(t_1, optional_string);
            rt::large_temp!(t_2, Signature);
            rt::temp!(t_3, optional_string);
            rt::ok!(Declarations::DeclareMacro(
                &raw const (*(*decl).base.base.name).value,
                true,
                {
                    optional_string::__Cr_ctor_string_ref_0_string_ref_389_cfa48(
                        t_1.p(),
                        &raw mut (*decl).external_assembler_name,
                    );
                    t_1.live()
                },
                {
                    rt::ok!(TypeVisitor::MakeSignature(t_2.p(), decl as *const CallableDeclaration));
                    t_2.live()
                },
                optional_Statement_ptr::new_nullopt_t(nullopt),
                {
                    optional_string::__Cr_ctor_optional_string_ref_c1eb7(t_3.p(), &raw const (*decl).base.op);
                    t_3.live()
                },
                true
            ))
        };
        Declarable::SetIdentifierPosition(macro_ as *mut Declarable, &raw const (*(*decl).base.base.name).base.pos);
        Declarable::SetPosition(macro_ as *mut Declarable, &raw const (*(decl as *mut AstNode)).pos);
        if GlobalContext::collect_kythe_data() {
            KytheData::AddFunctionDefinition(macro_ as *mut Callable);
        }
    }

    pub unsafe fn Visit_TorqueBuiltinDeclaration_ptr(decl: *mut TorqueBuiltinDeclaration) {
        rt::large!(signature, Signature);
        rt::ok!(TypeVisitor::MakeSignature(signature, decl as *const CallableDeclaration));
        let _signature = rt::guard(signature);
        if optional_string::__Cr_to_bool_const_cd2ea(&raw const (*decl).use_counter_name)
            && (vector_const_Type_ptr::empty(Signature::types(signature))
                || (*vector_const_Type_ptr::op_index_const(Signature::types(signature), 0)
                    != rt::ok!(TypeOracle::GetNativeContextType())
                    && *vector_const_Type_ptr::op_index_const(Signature::types(signature), 0)
                        != rt::ok!(TypeOracle::GetContextType())))
        {
            {
                torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_f983b(c"@incrementUseCounter requires the builtin's first parameter to be of type Context or NativeContext, but found type ".as_ptr() as *const [i8; 116], *vector_const_Type_ptr::op_index_const(Signature::types(signature), 0));
                return rt::nothing();
            };
        }
        let builtin: *mut Builtin = {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::large_temp!(t_3, Signature);
            rt::temp!(t_4, optional_string);
            rt::ok!(Self::CreateBuiltin(
                decl as *mut BuiltinDeclaration,
                {
                    string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*(*decl).base.name).value);
                    t_1.live()
                },
                {
                    string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const (*(*decl).base.name).value);
                    t_2.live()
                },
                {
                    Signature::torque_ctor_Signature_ref_a3ed6(t_3.p(), signature);
                    t_3.live()
                },
                {
                    optional_string::__Cr_ctor_optional_string_ref_c1eb7(t_4.p(), &raw const (*decl).use_counter_name);
                    t_4.live()
                },
                (*decl).body
            ))
        };
        Declarable::SetIdentifierPosition(builtin as *mut Declarable, &raw const (*(*decl).base.name).base.pos);
        Declarable::SetPosition(builtin as *mut Declarable, &raw const (*(decl as *mut AstNode)).pos);
        if GlobalContext::collect_kythe_data() {
            KytheData::AddFunctionDefinition(builtin as *mut Callable);
        }
        Declarations::Declare_Builtin(&raw const (*(*decl).base.name).value, builtin);
    }

    pub unsafe fn Visit_TorqueMacroDeclaration_ptr(decl: *mut TorqueMacroDeclaration) {
        let macro_: *mut Macro = {
            rt::temp!(t_3, optional_string);
            rt::large_temp!(t_1, Signature);
            rt::temp!(t_2, optional_string);
            rt::ok!(Declarations::DeclareMacro(
                &raw const (*(*decl).base.base.name).value,
                (*decl).export_to_csa,
                {
                    *t_3.p() = optional_string::__Cr_new_nullopt_t_8e6df(nullopt);
                    t_3.live()
                },
                {
                    rt::ok!(TypeVisitor::MakeSignature(t_1.p(), decl as *const CallableDeclaration));
                    t_1.live()
                },
                (*decl).body,
                {
                    optional_string::__Cr_ctor_optional_string_ref_c1eb7(t_2.p(), &raw const (*decl).base.op);
                    t_2.live()
                },
                true
            ))
        };
        Declarable::SetIdentifierPosition(macro_ as *mut Declarable, &raw const (*(*decl).base.base.name).base.pos);
        Declarable::SetPosition(macro_ as *mut Declarable, &raw const (*(decl as *mut AstNode)).pos);
        if (*decl).supports_tsa {
            Macro::SetSupportsTSA(macro_, true);
        }
        if GlobalContext::collect_kythe_data() {
            KytheData::AddFunctionDefinition(macro_ as *mut Callable);
        }
    }

    pub unsafe fn Visit_IntrinsicDeclaration_ptr(decl: *mut IntrinsicDeclaration) {
        {
            rt::large_temp!(t_1, Signature);
            rt::ok!(Declarations::DeclareIntrinsic(&raw const (*(*decl).base.name).value, {
                rt::ok!(TypeVisitor::MakeSignature(t_1.p(), decl as *const CallableDeclaration));
                t_1.live()
            }))
        };
    }

    pub unsafe fn Visit_ConstDeclaration_ptr(decl: *mut ConstDeclaration) {
        let constant = rt::ok!(Declarations::DeclareNamespaceConstant(
            (*decl).name,
            rt::ok!(TypeVisitor::ComputeType((*decl).type_)),
            (*decl).expression
        ));
        if GlobalContext::collect_kythe_data() {
            KytheData::AddConstantDefinition(constant as *const Value);
        }
    }

    pub unsafe fn Visit_SpecializationDeclaration_ptr(decl: *mut SpecializationDeclaration) {
        let mut generic_list = rt::room!(vector_GenericCallable_ptr);
        rt::ok!(Declarations::LookupGeneric(&raw mut generic_list, &raw const (*(*decl).base.name).value));
        let _generic_list = rt::guard(&raw mut generic_list);
        // Find the matching generic specialization based on the concrete parameter
        // list.
        let mut matching_generic: *mut GenericCallable = std::ptr::null_mut::<GenericCallable>();
        rt::large!(signature_with_types, Signature);
        rt::ok!(TypeVisitor::MakeSignature(signature_with_types, decl as *const CallableDeclaration));
        let _signature_with_types = rt::guard(signature_with_types);
        for generic in rt::values(
            vector_GenericCallable_ptr::begin(&raw mut generic_list).__i_,
            vector_GenericCallable_ptr::end(&raw mut generic_list).__i_,
        ) {
            // This argument inference is just to trigger constraint checking on the
            // generic arguments.
            let mut inference = rt::room!(TypeArgumentInference);
            {
                rt::temp!(t_1, vector_const_Type_ptr);
                rt::temp!(t_2, vector_optional_const_Type_ptr);
                rt::ok!(GenericCallable::InferSpecializationTypes(
                    &raw mut inference,
                    generic,
                    {
                        rt::ok!(TypeVisitor::ComputeTypeVector(t_1.p(), &raw const (*decl).generic_parameters));
                        t_1.live()
                    },
                    {
                        *t_2.p() = vector_optional_const_Type_ptr::new();
                        t_2.live()
                    }
                ));
            }
            let _inference = rt::guard(&raw mut inference);
            if TypeArgumentInference::HasFailed(&raw const inference) {
                continue;
            }
            rt::large!(generic_signature_with_types, Signature);
            {
                rt::temp!(t_3, SpecializationKey_GenericCallable);
                rt::ok!(Self::MakeSpecializedSignature(generic_signature_with_types, {
                    let v_4 = t_3.p();
                    (*v_4).generic = generic;
                    rt::ok!(TypeVisitor::ComputeTypeVector(
                        &raw mut (*v_4).specialized_types,
                        &raw const (*decl).generic_parameters
                    ));
                    t_3.live()
                }));
            }
            let _generic_signature_with_types = rt::guard(generic_signature_with_types);
            if Signature::HasSameTypesAs(
                signature_with_types,
                generic_signature_with_types,
                parameter_mode::kIgnoreImplicit,
            ) {
                if !matching_generic.is_null() {
                    rt::large!(stream, stringstream);
                    stringstream::ctor(stream);
                    let _stream = rt::guard(stream);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_GenericCallable_ref(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_GenericCallable_ref(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl(
                                            op_shl_char_traits_i8_i8_ptr(
                                                (stream as *mut u8).add(16) as *mut ostream,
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
                        rt::temp!(t_5, string);
                        {
                            ReportError_string({
                                stringstream::str__const(t_5.p(), stream);
                                t_5.live()
                            });
                            return rt::nothing();
                        }
                    }
                }
                matching_generic = generic;
            }
        }
        if matching_generic.is_null() {
            rt::large!(stream, stringstream);
            stringstream::ctor(stream);
            let _stream_2 = rt::guard(stream);
            if vector_GenericCallable_ptr::empty(&raw const generic_list) {
                op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        (stream as *mut u8).add(16) as *mut ostream,
                        c"no generic defined with the name ".as_ptr(),
                    ),
                    (*decl).base.name,
                );
                {
                    rt::temp!(t_6, string);
                    {
                        ReportError_string({
                            stringstream::str__const(t_6.p(), stream);
                            t_6.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        (stream as *mut u8).add(16) as *mut ostream,
                        c"specialization of ".as_ptr(),
                    ),
                    (*decl).base.name,
                ),
                c" doesn't match any generic declaration\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(16) as *mut ostream,
                c"specialization signature:".as_ptr(),
            );
            rt::ok!(op_shl_Signature_ref(
                op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, c"\n  ".as_ptr()),
                signature_with_types
            ));
            op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, c"\ncandidates are:".as_ptr());
            for generic in rt::values(
                vector_GenericCallable_ptr::begin(&raw mut generic_list).__i_,
                vector_GenericCallable_ptr::end(&raw mut generic_list).__i_,
            ) {
                {
                    rt::temp!(t_8, SpecializationKey_GenericCallable);
                    rt::large_temp!(t_7, Signature);
                    rt::ok!(op_shl_Signature_ref(
                        op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, c"\n  ".as_ptr()),
                        {
                            rt::ok!(Self::MakeSpecializedSignature(t_7.p(), {
                                let v_9 = t_8.p();
                                (*v_9).generic = generic;
                                rt::ok!(TypeVisitor::ComputeTypeVector(
                                    &raw mut (*v_9).specialized_types,
                                    &raw const (*decl).generic_parameters
                                ));
                                t_8.live()
                            }));
                            t_7.live()
                        }
                    ))
                };
            }
            {
                rt::temp!(t_10, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_10.p(), stream);
                        t_10.live()
                    });
                    return rt::nothing();
                }
            }
        }
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::AddDefinition(
                (*(*decl).base.name).base.pos,
                Declarable::IdentifierPosition(matching_generic as *const Declarable),
            );
        }
        let generic_declaration = GenericDeclarable_Callable_ptr_6e9c::declaration(
            matching_generic as *const GenericDeclarable_Callable_ptr_6e9c,
        );
        {
            rt::temp!(t_11, SpecializationKey_GenericCallable);
            rt::ok!(Self::Specialize(
                {
                    let v_12 = t_11.p();
                    (*v_12).generic = matching_generic;
                    rt::ok!(TypeVisitor::ComputeTypeVector(
                        &raw mut (*v_12).specialized_types,
                        &raw const (*decl).generic_parameters
                    ));
                    t_11.live()
                },
                generic_declaration,
                optional_3c68::new_c9fe(decl),
                optional_Statement_ptr::new_Statement_ptr_ref_0((*decl).body),
                (*(decl as *mut AstNode)).pos
            ))
        };
    }

    pub unsafe fn Visit_ExternConstDeclaration_ptr(decl: *mut ExternConstDeclaration) {
        let type_ = rt::ok!(TypeVisitor::ComputeType((*decl).type_));
        if !((**(type_ as *const *const Type_vtable)).IsConstexpr)(type_) {
            rt::large!(stream, stringstream);
            stringstream::ctor(stream);
            let _stream = rt::guard(stream);
            op_shl_char_traits_i8_i8_ptr(
                rt::ok!(crate::src::torque::types::op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        (stream as *mut u8).add(16) as *mut ostream,
                        c"extern constants must have constexpr type, but found: \"".as_ptr()
                    ),
                    type_
                )),
                c"\"\n".as_ptr(),
            );
            {
                rt::temp!(t_1, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_1.p(), stream);
                        t_1.live()
                    });
                    return rt::nothing();
                }
            }
        }
        let constant: *mut ExternConstant = {
            rt::temp!(t_2, string);
            rt::ok!(Declarations::DeclareExternConstant((*decl).name, type_, {
                string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const (*decl).literal);
                t_2.live()
            }))
        };
        if GlobalContext::collect_kythe_data() {
            KytheData::AddConstantDefinition(constant as *const Value);
        }
    }

    pub unsafe fn Visit_CppIncludeDeclaration_ptr(decl: *mut CppIncludeDeclaration) {
        {
            rt::temp!(t_1, string);
            GlobalContext::AddCppInclude(
                {
                    string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*decl).include_path);
                    t_1.live()
                },
                (*decl).include_selector,
            );
        }
    }

    pub unsafe fn DeclareSpecializedTypes(key: *const SpecializationKey_GenericCallable) {
        let mut i: usize = 0;
        let generic_parameter_count = GenericParameters::size(GenericDeclarable_Callable_ptr_6e9c::generic_parameters(
            (*key).generic as *const GenericDeclarable_Callable_ptr_6e9c,
        ));
        if generic_parameter_count != vector_const_Type_ptr::size(&raw const (*key).specialized_types) {
            rt::large!(stream, stringstream);
            stringstream::ctor(stream);
            let _stream = rt::guard(stream);
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    (stream as *mut u8).add(16) as *mut ostream,
                                    c"Wrong generic argument count for specialization of \"".as_ptr(),
                                ),
                                GenericDeclarable_Callable_ptr_6e9c::name(
                                    (*key).generic as *const GenericDeclarable_Callable_ptr_6e9c,
                                ),
                            ),
                            c"\", expected: ".as_ptr(),
                        ),
                        generic_parameter_count,
                    ),
                    c", actual: ".as_ptr(),
                ),
                vector_const_Type_ptr::size(&raw const (*key).specialized_types),
            );
            {
                rt::temp!(t_1, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_1.p(), stream);
                        t_1.live()
                    });
                    return rt::nothing();
                }
            }
        }
        for type_ in rt::values(
            vector_const_Type_ptr::begin_const(&raw const (*key).specialized_types).__i_,
            vector_const_Type_ptr::end_const(&raw const (*key).specialized_types).__i_,
        ) {
            let generic_type_name = (*GenericParameters::op_index(
                GenericDeclarable_Callable_ptr_6e9c::generic_parameters(
                    (*key).generic as *const GenericDeclarable_Callable_ptr_6e9c,
                ),
                i,
            ))
            .name;
            i = i.wrapping_add(1);
            let alias = rt::ok!(Declarations::DeclareType(generic_type_name, type_));
            Declarable::SetIsUserDefined(alias as *mut Declarable, false);
        }
    }

    pub unsafe fn MakeSpecializedSignature(ret: *mut Signature, key: *const SpecializationKey_GenericCallable) {
        let mut generic_scope = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
        ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Scope_ptr(
            &raw mut generic_scope,
            Declarable::ParentScope((*key).generic as *const Declarable),
        );
        let _generic_scope = rt::guard(&raw mut generic_scope);
        // Create a temporary fake-namespace just to temporarily declare the
        // specialization aliases for the generic types to create a signature.
        rt::large!(tmp_namespace, Namespace);
        {
            rt::temp!(t_1, string);
            Namespace::ctor(tmp_namespace, {
                string::ctor_0(t_1.p(), c"_tmp".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        let _tmp_namespace = rt::guard(tmp_namespace);
        let mut tmp_namespace_scope = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
        ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Namespace_ptr(
            &raw mut tmp_namespace_scope,
            tmp_namespace,
        );
        let _tmp_namespace_scope = rt::guard(&raw mut tmp_namespace_scope);
        rt::ok!(Self::DeclareSpecializedTypes(key));
        rt::ok!(TypeVisitor::MakeSignature(
            ret,
            GenericDeclarable_Callable_ptr_6e9c::declaration(
                (*key).generic as *const GenericDeclarable_Callable_ptr_6e9c
            )
        ));
    }

    pub unsafe fn SpecializeImplicit(key: *const SpecializationKey_GenericCallable) -> *mut Callable {
        let body = GenericCallable::CallableBody((*key).generic);
        if !body.to_bool()
            && IntrinsicDeclaration::DynamicCast(GenericDeclarable_Callable_ptr_6e9c::declaration(
                (*key).generic as *const GenericDeclarable_Callable_ptr_6e9c,
            ) as *mut AstNode)
            .is_null()
        {
            {
                ReportError_i8_array_ref_66da(
                    c"missing specialization of ".as_ptr() as *const [i8; 27],
                    GenericDeclarable_Callable_ptr_6e9c::name(
                        (*key).generic as *const GenericDeclarable_Callable_ptr_6e9c,
                    ),
                    c" with types <".as_ptr() as *const [i8; 14],
                    &raw const (*key).specialized_types,
                    c"> declared at ".as_ptr() as *const [i8; 15],
                    &mut Declarable::Position((*key).generic as *const Declarable),
                );
                return rt::nothing();
            };
        }
        let mut requester = rt::room!(SpecializationRequester);
        {
            rt::temp!(t_1, string);
            SpecializationRequester::ctor_SourcePosition(
                &raw mut requester,
                *ContextualVariable_e4cb::Get(),
                *ContextualVariable_CurrentScope_Scope_ptr::Get(),
                {
                    string::ctor_0(t_1.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
            );
        }
        let _requester = rt::guard(&raw mut requester);
        let mut generic_scope = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
        ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Scope_ptr(
            &raw mut generic_scope,
            Declarable::ParentScope((*key).generic as *const Declarable),
        );
        let _generic_scope = rt::guard(&raw mut generic_scope);
        let result = rt::ok!(Self::Specialize(
            key,
            GenericDeclarable_Callable_ptr_6e9c::declaration(
                (*key).generic as *const GenericDeclarable_Callable_ptr_6e9c
            ),
            optional_3c68::new(nullopt),
            body,
            *ContextualVariable_e4cb::Get()
        ));
        Declarable::SetIsUserDefined(result as *mut Declarable, false);
        string::__Cr_op_assign_string_ref_d0e05(&raw mut requester.name, Callable::ReadableName(result));
        Scope::SetSpecializationRequester(result as *mut Scope, &raw const requester);
        let mut callable_scope = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
        ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Callable_ptr_ref(&raw mut callable_scope, result);
        let _callable_scope = rt::guard(&raw mut callable_scope);
        rt::ok!(Self::DeclareSpecializedTypes(key));
        result
    }

    pub unsafe fn Specialize(
        key: *const SpecializationKey_GenericCallable,
        declaration: *mut CallableDeclaration,
        mut explicit_specialization: optional_3c68,
        mut body: optional_Statement_ptr,
        mut position: SourcePosition,
    ) -> *mut Callable {
        let mut pos_scope = rt::room!(ContextualVariable_e4cb_Scope);
        ContextualVariable_e4cb_Scope::base_ctor_SourcePosition_ref_SourcePosition_ref_39_a16c4(
            &raw mut pos_scope,
            &raw mut position,
        );
        let _pos_scope = rt::guard(&raw mut pos_scope);
        let generic_parameter_count = GenericParameters::size(GenericDeclarable_Callable_ptr_6e9c::generic_parameters(
            (*key).generic as *const GenericDeclarable_Callable_ptr_6e9c,
        ));
        if generic_parameter_count != vector_const_Type_ptr::size(&raw const (*key).specialized_types) {
            rt::large!(stream, stringstream);
            stringstream::ctor(stream);
            let _stream = rt::guard(stream);
            {
                rt::temp!(t_1, string);
                rt::temp!(t_2, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            (stream as *mut u8).add(16) as *mut ostream,
                                            c"number of template parameters (".as_ptr(),
                                        ),
                                        {
                                            to_string_usize(
                                                t_1.p(),
                                                vector_const_Type_ptr::size(&raw const (*key).specialized_types),
                                            );
                                            t_1.live()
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
                )
            };
            {
                rt::temp!(t_3, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_3.p(), stream);
                        t_3.live()
                    });
                    return rt::nothing();
                }
            }
        }
        if GenericDeclarable_Callable_ptr_6e9c::GetSpecialization(
            (*key).generic as *const GenericDeclarable_Callable_ptr_6e9c,
            &raw const (*key).specialized_types,
        )
        .to_bool()
        {
            {
                ReportError_i8_array_ref_7f49(
                    c"cannot redeclare specialization of ".as_ptr() as *const [i8; 36],
                    GenericDeclarable_Callable_ptr_6e9c::name(
                        (*key).generic as *const GenericDeclarable_Callable_ptr_6e9c,
                    ),
                    c" with types <".as_ptr() as *const [i8; 14],
                    &raw const (*key).specialized_types,
                    c">".as_ptr() as *const [i8; 2],
                );
                return rt::nothing();
            };
        }
        rt::large!(type_signature, Signature);
        if explicit_specialization.to_bool() {
            rt::ok!(TypeVisitor::MakeSignature(
                type_signature,
                *optional_3c68::op_deref(&raw mut explicit_specialization) as *const CallableDeclaration
            ));
        } else {
            rt::ok!(Self::MakeSpecializedSignature(type_signature, key));
        }
        let _type_signature = rt::guard(type_signature);
        let mut generated_name = rt::room!(string);
        rt::ok!(Declarations::GetGeneratedCallableName(
            &raw mut generated_name,
            &raw const (*(*declaration).name).value,
            &raw const (*key).specialized_types
        ));
        let _generated_name = rt::guard(&raw mut generated_name);
        rt::large!(readable_name, stringstream);
        stringstream::ctor(readable_name);
        let _readable_name = rt::guard(readable_name);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                (readable_name as *mut u8).add(16) as *mut ostream,
                &raw const (*(*declaration).name).value,
            ),
            c"<".as_ptr(),
        );
        let mut first: bool = true;
        for t in rt::values(
            vector_const_Type_ptr::begin_const(&raw const (*key).specialized_types).__i_,
            vector_const_Type_ptr::end_const(&raw const (*key).specialized_types).__i_,
        ) {
            if !first {
                op_shl_char_traits_i8_i8_ptr((readable_name as *mut u8).add(16) as *mut ostream, c", ".as_ptr());
            }
            rt::ok!(crate::src::torque::types::op_shl((readable_name as *mut u8).add(16) as *mut ostream, t));
            first = false;
        }
        op_shl_char_traits_i8_i8_ptr((readable_name as *mut u8).add(16) as *mut ostream, c">".as_ptr());
        let mut callable = std::ptr::null_mut::<Callable>();
        if !MacroDeclaration::DynamicCast(declaration as *mut AstNode).is_null() {
            {
                rt::temp!(t_4, string);
                rt::temp!(t_5, string);
                rt::large_temp!(t_6, Signature);
                callable = rt::ok!(Declarations::CreateTorqueMacro(
                    {
                        string::__Cr_ctor_string_ref_366d5(t_4.p(), &raw const generated_name);
                        t_4.live()
                    },
                    {
                        stringstream::str__const(t_5.p(), readable_name);
                        t_5.live()
                    },
                    false,
                    {
                        Signature::torque_ctor_Signature_ref_a3ed6(t_6.p(), type_signature);
                        t_6.live()
                    },
                    optional_Statement_ptr::new_Statement_ptr_ref_0(*optional_Statement_ptr::__Cr_op_deref_e0d32(
                        &raw mut body
                    )),
                    true
                )) as *mut Callable;
            }
        } else if !IntrinsicDeclaration::DynamicCast(declaration as *mut AstNode).is_null() {
            callable = rt::ok!(Declarations::CreateIntrinsic(&raw const (*(*declaration).name).value, type_signature))
                as *mut Callable;
        } else {
            let builtin = BuiltinDeclaration::cast(declaration as *mut AstNode);
            let mut use_counter_name = optional_string::__Cr_new_590fe();
            let _use_counter_name = rt::guard(&raw mut use_counter_name);
            let torque_builtin = TorqueBuiltinDeclaration::DynamicCast(builtin as *mut AstNode);
            if !torque_builtin.is_null() {
                optional_string::__Cr_op_assign_optional_string_ref_956fb(
                    &raw mut use_counter_name,
                    &raw const (*torque_builtin).use_counter_name,
                );
            } else {
                optional_string::__Cr_op_assign_nullopt_t_e8149(&raw mut use_counter_name, nullopt);
            }
            {
                rt::temp!(t_7, string);
                rt::temp!(t_8, string);
                rt::large_temp!(t_9, Signature);
                rt::temp!(t_10, optional_string);
                callable = rt::ok!(Self::CreateBuiltin(
                    builtin,
                    {
                        GlobalContext::MakeUniqueName(t_7.p(), &raw const generated_name);
                        t_7.live()
                    },
                    {
                        stringstream::str__const(t_8.p(), readable_name);
                        t_8.live()
                    },
                    {
                        Signature::torque_ctor_Signature_ref_a3ed6(t_9.p(), type_signature);
                        t_9.live()
                    },
                    {
                        optional_string::__Cr_ctor_optional_string_ref_c1eb7(t_10.p(), &raw const use_counter_name);
                        t_10.live()
                    },
                    optional_Statement_ptr::new_Statement_ptr_ref_0(*optional_Statement_ptr::__Cr_op_deref_e0d32(
                        &raw mut body
                    ))
                )) as *mut Callable;
            }
        }
        Declarable::SetIdentifierPosition(
            callable as *mut Declarable,
            if explicit_specialization.to_bool() {
                &raw mut (*(**optional_3c68::op_deref(&raw mut explicit_specialization)).base.name).base.pos
            } else {
                &raw mut (*(*declaration).name).base.pos
            },
        );
        if GlobalContext::collect_kythe_data() && Intrinsic::DynamicCast(callable as *mut Declarable).is_null() {
            KytheData::AddFunctionDefinition(callable);
        }
        rt::ok!(GenericDeclarable_Callable_ptr_6e9c::AddSpecialization(
            (*key).generic as *mut GenericDeclarable_Callable_ptr_6e9c,
            &raw const (*key).specialized_types,
            callable
        ));
        callable
    }
}

impl PredeclarationVisitor {
    pub unsafe fn ResolvePredeclarations() {
        let all_declarables: *const vector_unique_ptr_Declarable = GlobalContext::AllDeclarables();
        let mut i: usize = 0;
        while i < vector_unique_ptr_Declarable::size(all_declarables) {
            let declarable: *mut Declarable = (*vector_unique_ptr_Declarable::op_index(all_declarables, i)).get();
            let alias = TypeAlias::DynamicCast(declarable) as *const TypeAlias;
            if !alias.is_null() {
                let mut scope_activator = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
                ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Scope_ptr(
                    &raw mut scope_activator,
                    Declarable::ParentScope(alias as *const Declarable),
                );
                let _scope_activator = rt::guard(&raw mut scope_activator);
                let mut position_activator = rt::room!(ContextualVariable_e4cb_Scope);
                ContextualVariable_e4cb_Scope::ctor_SourcePosition(
                    &raw mut position_activator,
                    &mut Declarable::Position(alias as *const Declarable),
                );
                let _position_activator = rt::guard(&raw mut position_activator);
                rt::ok!(TypeAlias::Resolve(alias));
            }
            i = i.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PredeclarationVisitor {
    pub _empty: u8,
}

impl PredeclarationVisitor {
    #[inline]
    pub unsafe fn Predeclare(ast: *mut Ast) {
        let mut current_namespace = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
        ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Namespace_ptr(
            &raw mut current_namespace,
            GlobalContext::GetDefaultNamespace(),
        );
        let _current_namespace = rt::guard(&raw mut current_namespace);
        let range_1: *mut vector_Declaration_ptr = Ast::declarations(ast);
        for child in rt::values(vector_Declaration_ptr::begin(range_1).__i_, vector_Declaration_ptr::end(range_1).__i_)
        {
            rt::ok!(Self::Predeclare_Declaration_ptr(child));
        }
    }

    #[inline]
    pub unsafe fn Predeclare_NamespaceDeclaration_ptr(decl: *mut NamespaceDeclaration) {
        let mut current_scope = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
        ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Namespace_ptr(
            &raw mut current_scope,
            rt::ok!(GetOrCreateNamespace(&raw const (*decl).name)),
        );
        let _current_scope = rt::guard(&raw mut current_scope);
        let range_1: *mut vector_Declaration_ptr = &raw mut (*decl).declarations;
        for child in rt::values(vector_Declaration_ptr::begin(range_1).__i_, vector_Declaration_ptr::end(range_1).__i_)
        {
            rt::ok!(Self::Predeclare_Declaration_ptr(child));
        }
    }

    #[inline]
    pub unsafe fn Predeclare_TypeDeclaration_ptr(decl: *mut TypeDeclaration) {
        let alias = rt::ok!(Declarations::PredeclareTypeAlias((*decl).name, decl, false));
        Declarable::SetPosition(alias as *mut Declarable, &raw const (*decl).base.base.pos);
        Declarable::SetIdentifierPosition(alias as *mut Declarable, &raw const (*(*decl).name).base.pos);
        if GlobalContext::collect_kythe_data() {
            KytheData::AddTypeDefinition(alias as *const Declarable);
        }
    }

    #[inline]
    pub unsafe fn Predeclare_StructDeclaration_ptr(decl: *mut StructDeclaration) {
        let alias = rt::ok!(Declarations::PredeclareTypeAlias((*decl).base.name, decl as *mut TypeDeclaration, false));
        Declarable::SetPosition(alias as *mut Declarable, &raw const (*(decl as *mut AstNode)).pos);
        Declarable::SetIdentifierPosition(alias as *mut Declarable, &raw const (*(*decl).base.name).base.pos);
        if GlobalContext::collect_kythe_data() {
            KytheData::AddTypeDefinition(alias as *const Declarable);
        }
    }

    #[inline]
    pub unsafe fn Predeclare_GenericTypeDeclaration_ptr(generic_decl: *mut GenericTypeDeclaration) {
        Declarations::DeclareGenericType(&raw const (*(*(*generic_decl).declaration).name).value, generic_decl);
    }

    #[inline]
    pub unsafe fn Predeclare_GenericCallableDeclaration_ptr(generic_decl: *mut GenericCallableDeclaration) {
        Declarations::DeclareGenericCallable(&raw const (*(*(*generic_decl).declaration).name).value, generic_decl);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationVisitor {
    pub _empty: u8,
}

impl DeclarationVisitor {
    #[inline]
    pub unsafe fn Visit(ast: *mut Ast) {
        let mut current_namespace = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
        ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Namespace_ptr(
            &raw mut current_namespace,
            GlobalContext::GetDefaultNamespace(),
        );
        let _current_namespace = rt::guard(&raw mut current_namespace);
        let range_1: *mut vector_Declaration_ptr = Ast::declarations(ast);
        for child in rt::values(vector_Declaration_ptr::begin(range_1).__i_, vector_Declaration_ptr::end(range_1).__i_)
        {
            rt::ok!(Self::Visit_Declaration_ptr(child));
        }
    }

    #[inline]
    pub unsafe fn Visit_NamespaceDeclaration_ptr(decl: *mut NamespaceDeclaration) {
        let mut current_scope = rt::room!(ContextualVariable_CurrentScope_Scope_ptr_Scope);
        ContextualVariable_CurrentScope_Scope_ptr_Scope::ctor_Namespace_ptr(
            &raw mut current_scope,
            rt::ok!(GetOrCreateNamespace(&raw const (*decl).name)),
        );
        let _current_scope = rt::guard(&raw mut current_scope);
        let range_1: *mut vector_Declaration_ptr = &raw mut (*decl).declarations;
        for child in rt::values(vector_Declaration_ptr::begin(range_1).__i_, vector_Declaration_ptr::end(range_1).__i_)
        {
            rt::ok!(Self::Visit_Declaration_ptr(child));
        }
    }

    #[inline]
    pub unsafe fn Visit_TypeDeclaration_ptr(decl: *mut TypeDeclaration) {
        // Looking up the type will trigger type computation; this ensures errors
        // are reported even if the type is unused.
        rt::ok!(Declarations::LookupType((*decl).name));
    }

    #[inline]
    pub unsafe fn Visit_StructDeclaration_ptr(decl: *mut StructDeclaration) {
        rt::ok!(Declarations::LookupType((*decl).base.name));
    }
}
