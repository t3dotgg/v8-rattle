// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/declaration-visitor.cc, src/torque/declaration-visitor.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_string_0};
use crate::lib::__vector::vector::{
    GenericParameters, __Cr_vector_Identifier_ptr_91199, vector_Declarable_ptr, vector_Declaration_ptr,
    vector_GenericCallable_ptr, vector_Namespace_ptr, vector_TypeExpression_ptr, vector_const_Type_ptr,
    vector_optional_const_Type_ptr, vector_unique_ptr_Declarable,
};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::contextual::{ContextualVariable, ContextualVariable_Scope};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{FatalNoSecurityImpact, kUnimplementedCodeMessage};
use crate::src::torque::ast::{
    AbstractTypeDeclaration, Ast, AstNode, BitFieldStructDeclaration, BuiltinDeclaration, CallableDeclaration,
    ClassDeclaration, ConstDeclaration, CppIncludeDeclaration, Declaration, ExternConstDeclaration,
    ExternalBuiltinDeclaration, ExternalMacroDeclaration, ExternalRuntimeDeclaration, GenericCallableDeclaration,
    GenericTypeDeclaration, IntrinsicDeclaration, MacroDeclaration, NamespaceDeclaration, SpecializationDeclaration,
    Statement, StructDeclaration, TorqueBuiltinDeclaration, TorqueMacroDeclaration, TypeAliasDeclaration,
    TypeDeclaration, ast_node_kind, op_shl,
};
use crate::src::torque::declarable::{
    Builtin, Builtin_Kind, Callable, CurrentScope, Declarable, ExternConstant, GenericCallable, GenericDeclarable,
    Intrinsic, Macro, Namespace, NamespaceConstant, QualifiedName, RuntimeFunction, Scope, SpecializationRequester,
    TypeAlias, Value, builtin_flag, op_shl_GenericCallable_ref,
};
use crate::src::torque::declarations::{Declarations, FilterDeclarables_Namespace};
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::kythe_data::KytheData;
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{CurrentSourcePosition, SourcePosition};
use crate::src::torque::type_inference::TypeArgumentInference;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::type_visitor::TypeVisitor;
use crate::src::torque::types::{Signature, SpecializationKey, Type, Type_vtable, op_shl_Signature_ref, parameter_mode};
use crate::src::torque::utils::{
    Error_i8_array_ref_1cbd, Error_i8_array_ref_1f99, Error_i8_array_ref_80,
    Error_i8_array_ref_Identifier_ptr_ref_i8_array_ref_80, Error_i8_array_ref_Type_ref_i8_array_ref_80, MessageBuilder,
    ReportError, ReportError_i8_array_ref_66da, ReportError_i8_array_ref_7f49, ReportError_i8_array_ref_Type_ref_95,
    ReportError_string,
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
        rt::local!(scope, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
        ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
            scope,
            &raw mut (*decl).base.pos,
        );
        let _scope = rt::guard(scope);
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
        rt::local!(scope, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
        ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
            scope,
            &raw mut (*decl).base.pos,
        );
        let _scope = rt::guard(scope);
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
        use_counter_name: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
        body: __Cr_optional_15d95<*mut Statement>,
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
        let mut has_custom_interface_descriptor = false;
        let mut supports_tsa = false;
        if (*(decl as *mut AstNode)).kind == ast_node_kind::kTorqueBuiltinDeclaration {
            has_custom_interface_descriptor =
                (*(decl as *mut TorqueBuiltinDeclaration)).has_custom_interface_descriptor;
            supports_tsa = (*(decl as *mut TorqueBuiltinDeclaration)).supports_tsa;
        }
        if varargs && !javascript {
            {
                rt::temp!(t_1, MessageBuilder);
                Error_i8_array_ref_Identifier_ptr_ref_i8_array_ref_80::<25, 28>(
                    t_1.p(),
                    c"Rest parameters require ".as_ptr() as *const [i8; 25],
                    &raw mut (*decl).base.name,
                    c" to be a JavaScript builtin".as_ptr() as *const [i8; 28],
                );
                t_1.live();
            }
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
                            Error_i8_array_ref_80::<60>(
                                t_2.p(),
                                c"Return type of JavaScript-linkage builtins has to be JSAny.".as_ptr()
                                    as *const [i8; 60],
                            );
                            t_2.live()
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
                                    Error_i8_array_ref_80::<75>(
                                        t_4.p(),
                                        c"Parameters of JavaScript-linkage builtins have to be a supertype of JSAny."
                                            .as_ptr() as *const [i8; 75],
                                    );
                                    t_4.live()
                                },
                                (**vector_TypeExpression_ptr::op_index(&raw mut (*decl).base.parameters.types, i))
                                    .base
                                    .pos,
                            );
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
        }
        let mut i: usize = 0;
        while i < vector_const_Type_ptr::size(Signature::types(signature)) {
            let parameter_type = *vector_const_Type_ptr::op_index_const(Signature::types(signature), i);
            if Type::StructSupertype(parameter_type).__Cr_to_bool_const_b2e93() {
                {
                    rt::temp!(t_5, MessageBuilder);
                    rt::ok!(Error_i8_array_ref_1cbd(
                        t_5.p(),
                        c"Builtin do not support structs as arguments, but argument ".as_ptr() as *const [i8; 59],
                        __Cr_vector_Identifier_ptr_91199::op_index(&raw mut (*signature).parameter_names, i),
                        c" has type ".as_ptr() as *const [i8; 11],
                        *vector_const_Type_ptr::op_index_const(Signature::types(signature), i),
                        c".".as_ptr() as *const [i8; 2]
                    ));
                    t_5.live();
                }
            }
            if Type::IsFloat32(parameter_type) || Type::IsFloat64(parameter_type) {
                if !has_custom_interface_descriptor {
                    {
                        rt::temp!(t_6, MessageBuilder);
                        rt::ok!(Error_i8_array_ref_1f99(t_6.p(), c"Builtin ".as_ptr() as *const [i8; 9], external_name, c" needs a custom interface descriptor, because it uses type ".as_ptr() as *const [i8; 60], parameter_type, c" for argument ".as_ptr() as *const [i8; 15], __Cr_vector_Identifier_ptr_91199::op_index(&raw mut (*signature).parameter_names, i), c". One reason being that the default descriptor defines xmm0 to be the first floating point argument register, which is current used as scratch on ia32 and cannot be allocated.".as_ptr() as *const [i8; 176]));
                        t_6.live();
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        if Type::StructSupertype((*signature).return_type).__Cr_to_bool_const_b2e93() && javascript {
            {
                rt::temp!(t_7, MessageBuilder);
                rt::ok!(Error_i8_array_ref_Type_ref_i8_array_ref_80::<72, 2>(
                    t_7.p(),
                    c"Builtins with JS linkage cannot return structs, but the return type is ".as_ptr()
                        as *const [i8; 72],
                    (*signature).return_type,
                    c".".as_ptr() as *const [i8; 2]
                ));
                t_7.live();
            }
        }
        if (*signature).return_type == rt::ok!(TypeOracle::GetVoidType()) {
            {
                rt::temp!(t_8, MessageBuilder);
                Error_i8_array_ref_80::<39>(
                    t_8.p(),
                    c"Builtins cannot have return type void.".as_ptr() as *const [i8; 39],
                );
                t_8.live();
            }
        }
        let mut flags: Flags<i32, i32> = Flags::<i32, i32>::base_new_T_a7beb(builtin_flag::kNone);
        if has_custom_interface_descriptor {
            Flags::<i32, i32>::base_op_or_assign_T_4c4fb(&raw mut flags, builtin_flag::kCustomInterfaceDescriptor);
        }
        if supports_tsa {
            Flags::<i32, i32>::base_op_or_assign_T_4c4fb(&raw mut flags, builtin_flag::kSupportsTSA);
        }
        let builtin: *mut Builtin = {
            rt::temp!(t_9, string);
            rt::temp!(t_10, string);
            rt::temp!(t_11, Signature);
            rt::temp!(t_12, __Cr_optional_695cf<string, __optional_move_base_string_0>);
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
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_aba3b(
                        t_12.p(),
                        use_counter_name,
                    );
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
            rt::temp!(t_3, Signature);
            rt::temp!(t_4, __Cr_optional_695cf<string, __optional_move_base_string_0>);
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
                    *t_4.p() =
                        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_new_nullopt_t_77985(nullopt);
                    t_4.live()
                },
                __Cr_optional_15d95::<*mut Statement>::__Cr_new_nullopt_t_f4201(nullopt)
            ))
        };
        Declarable::SetIdentifierPosition(builtin as *mut Declarable, &raw const (*(*decl).base.base.name).base.pos);
        Declarations::Declare::<Builtin>(&raw const (*(*decl).base.base.name).value, builtin);
    }

    pub unsafe fn Visit_ExternalRuntimeDeclaration_ptr(decl: *mut ExternalRuntimeDeclaration) {
        rt::local!(signature, Signature);
        rt::ok!(TypeVisitor::MakeSignature(signature, decl as *const CallableDeclaration));
        let _signature = rt::guard(signature);
        if vector_const_Type_ptr::empty(&raw const (*signature).parameter_types.types) {
            {
                ReportError::<85>(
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
                ReportError_i8_array_ref_Type_ref_95::<111>(c"first parameter to runtime functions has to be the context and have type Context or NoContext, but found type ".as_ptr() as *const [i8; 111], *vector_const_Type_ptr::op_index(&raw mut (*signature).parameter_types.types, 0));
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
                ReportError_i8_array_ref_Type_ref_95::<72>(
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
                    ReportError_i8_array_ref_Type_ref_95::<74>(
                        c"runtime functions can only take strong tagged parameters, but found type ".as_ptr()
                            as *const [i8; 74],
                        parameter_type,
                    );
                    return rt::nothing();
                };
            }
        }
        let function: *mut RuntimeFunction =
            rt::ok!(Declarations::DeclareRuntimeFunction(&raw const (*(*decl).base.name).value, signature));
        Declarable::SetIdentifierPosition(function as *mut Declarable, &raw const (*(*decl).base.name).base.pos);
        Declarable::SetPosition(function as *mut Declarable, &raw const (*(decl as *mut AstNode)).pos);
        if GlobalContext::collect_kythe_data() {
            KytheData::AddFunctionDefinition(function as *mut Callable);
        }
    }

    pub unsafe fn Visit_ExternalMacroDeclaration_ptr(decl: *mut ExternalMacroDeclaration) {
        let macro_: *mut Macro = {
            rt::temp!(t_1, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            rt::temp!(t_2, Signature);
            rt::temp!(t_3, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            rt::ok!(Declarations::DeclareMacro(
                &raw const (*(*decl).base.base.name).value,
                true,
                {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(
                        t_1.p(),
                        &raw mut (*decl).external_assembler_name,
                    );
                    t_1.live()
                },
                {
                    rt::ok!(TypeVisitor::MakeSignature(t_2.p(), decl as *const CallableDeclaration));
                    t_2.live()
                },
                __Cr_optional_15d95::<*mut Statement>::__Cr_new_nullopt_t_f4201(nullopt),
                {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_c1eb7(
                        t_3.p(),
                        &raw const (*decl).base.op,
                    );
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
        rt::local!(signature, Signature);
        rt::ok!(TypeVisitor::MakeSignature(signature, decl as *const CallableDeclaration));
        let _signature = rt::guard(signature);
        if __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_to_bool_const_a5a8d(
            &raw const (*decl).use_counter_name,
        ) && (vector_const_Type_ptr::empty(Signature::types(signature))
            || (*vector_const_Type_ptr::op_index_const(Signature::types(signature), 0)
                != rt::ok!(TypeOracle::GetNativeContextType())
                && *vector_const_Type_ptr::op_index_const(Signature::types(signature), 0)
                    != rt::ok!(TypeOracle::GetContextType())))
        {
            {
                ReportError_i8_array_ref_Type_ref_95::<116>(c"@incrementUseCounter requires the builtin's first parameter to be of type Context or NativeContext, but found type ".as_ptr() as *const [i8; 116], *vector_const_Type_ptr::op_index_const(Signature::types(signature), 0));
                return rt::nothing();
            };
        }
        let builtin: *mut Builtin = {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, Signature);
            rt::temp!(t_4, __Cr_optional_695cf<string, __optional_move_base_string_0>);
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
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_c1eb7(
                        t_4.p(),
                        &raw const (*decl).use_counter_name,
                    );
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
        Declarations::Declare::<Builtin>(&raw const (*(*decl).base.name).value, builtin);
    }

    pub unsafe fn Visit_TorqueMacroDeclaration_ptr(decl: *mut TorqueMacroDeclaration) {
        let macro_: *mut Macro = {
            rt::temp!(t_3, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            rt::temp!(t_1, Signature);
            rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            rt::ok!(Declarations::DeclareMacro(
                &raw const (*(*decl).base.base.name).value,
                (*decl).export_to_csa,
                {
                    *t_3.p() =
                        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_new_nullopt_t_77985(nullopt);
                    t_3.live()
                },
                {
                    rt::ok!(TypeVisitor::MakeSignature(t_1.p(), decl as *const CallableDeclaration));
                    t_1.live()
                },
                (*decl).body,
                {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_c1eb7(
                        t_2.p(),
                        &raw const (*decl).base.op,
                    );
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
            rt::temp!(t_1, Signature);
            rt::ok!(Declarations::DeclareIntrinsic(&raw const (*(*decl).base.name).value, {
                rt::ok!(TypeVisitor::MakeSignature(t_1.p(), decl as *const CallableDeclaration));
                t_1.live()
            }));
        }
    }

    pub unsafe fn Visit_ConstDeclaration_ptr(decl: *mut ConstDeclaration) {
        let constant: *mut NamespaceConstant = rt::ok!(Declarations::DeclareNamespaceConstant(
            (*decl).name,
            rt::ok!(TypeVisitor::ComputeType((*decl).type_)),
            (*decl).expression
        ));
        if GlobalContext::collect_kythe_data() {
            KytheData::AddConstantDefinition(constant as *const Value);
        }
    }

    pub unsafe fn Visit_SpecializationDeclaration_ptr(decl: *mut SpecializationDeclaration) {
        rt::local!(generic_list, vector_GenericCallable_ptr);
        rt::ok!(Declarations::LookupGeneric(generic_list, &raw const (*(*decl).base.name).value));
        let _generic_list = rt::guard(generic_list);
        // Find the matching generic specialization based on the concrete parameter
        // list.
        let mut matching_generic: *mut GenericCallable = std::ptr::null_mut::<GenericCallable>();
        rt::local!(signature_with_types, Signature);
        rt::ok!(TypeVisitor::MakeSignature(signature_with_types, decl as *const CallableDeclaration));
        let _signature_with_types = rt::guard(signature_with_types);
        for generic in rt::values(
            vector_GenericCallable_ptr::begin(generic_list).__i_,
            vector_GenericCallable_ptr::end(generic_list).__i_,
        ) {
            // This argument inference is just to trigger constraint checking on the
            // generic arguments.
            rt::local!(inference, TypeArgumentInference);
            {
                rt::temp!(t_1, vector_const_Type_ptr);
                rt::temp!(t_2, vector_optional_const_Type_ptr);
                rt::ok!(GenericCallable::InferSpecializationTypes(
                    inference,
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
            let _inference = rt::guard(inference);
            if TypeArgumentInference::HasFailed(inference) {
                continue;
            }
            rt::local!(generic_signature_with_types, Signature);
            {
                rt::temp!(t_3, SpecializationKey<GenericCallable>);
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
                    rt::local!(stream, stringstream);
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
            rt::local!(stream, stringstream);
            stringstream::ctor(stream);
            let _stream_2 = rt::guard(stream);
            if vector_GenericCallable_ptr::empty(generic_list) {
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
                vector_GenericCallable_ptr::begin(generic_list).__i_,
                vector_GenericCallable_ptr::end(generic_list).__i_,
            ) {
                {
                    rt::temp!(t_8, SpecializationKey<GenericCallable>);
                    rt::temp!(t_7, Signature);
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
                    ));
                }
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
        let generic_declaration: *mut CallableDeclaration =
            GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::torque_declaration_const_b53fb(
                matching_generic as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>,
            );
        {
            rt::temp!(t_11, SpecializationKey<GenericCallable>);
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
                __Cr_optional_15d95::<*const SpecializationDeclaration>::new_c9fe(decl),
                __Cr_optional_15d95::<*mut Statement>::__Cr_new_T_389_124fd((*decl).body),
                (*(decl as *mut AstNode)).pos
            ));
        }
    }

    pub unsafe fn Visit_ExternConstDeclaration_ptr(decl: *mut ExternConstDeclaration) {
        let type_: *const Type = rt::ok!(TypeVisitor::ComputeType((*decl).type_));
        if !((**(type_ as *const *const Type_vtable)).IsConstexpr)(type_) {
            rt::local!(stream, stringstream);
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

    pub unsafe fn DeclareSpecializedTypes(key: *const SpecializationKey<GenericCallable>) {
        let mut i: usize = 0;
        let generic_parameter_count: usize = GenericParameters::size(GenericDeclarable::<
            *mut Callable,
            *mut GenericCallableDeclaration,
        >::torque_generic_parameters_const_cb39d(
            (*key).generic as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>,
        ));
        if generic_parameter_count != vector_const_Type_ptr::size(&raw const (*key).specialized_types) {
            rt::local!(stream, stringstream);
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
                                GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::name(
                                    (*key).generic
                                        as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>,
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
            let generic_type_name = (*GenericParameters::op_index_const(GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::torque_generic_parameters_const_cb39d((*key).generic as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>), i)).name;
            i = i.wrapping_add(1);
            let alias: *mut TypeAlias = rt::ok!(Declarations::DeclareType(generic_type_name, type_));
            Declarable::SetIsUserDefined(alias as *mut Declarable, false);
        }
    }

    pub unsafe fn MakeSpecializedSignature(ret: *mut Signature, key: *const SpecializationKey<GenericCallable>) {
        rt::local!(generic_scope, ContextualVariable_Scope<CurrentScope, *mut Scope>);
        ContextualVariable_Scope::<CurrentScope, *mut Scope>::ctor_Scope_ptr_ref(
            generic_scope,
            Declarable::ParentScope((*key).generic as *const Declarable),
        );
        let _generic_scope = rt::guard(generic_scope);
        // Create a temporary fake-namespace just to temporarily declare the
        // specialization aliases for the generic types to create a signature.
        rt::local!(tmp_namespace, Namespace);
        {
            rt::temp!(t_1, string);
            Namespace::ctor(tmp_namespace, {
                string::ctor_0(t_1.p(), c"_tmp".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            });
        }
        let _tmp_namespace = rt::guard(tmp_namespace);
        rt::local!(tmp_namespace_scope, ContextualVariable_Scope<CurrentScope, *mut Scope>);
        ContextualVariable_Scope::<CurrentScope, *mut Scope>::base_ctor_T_39_a03a3::<Namespace>(
            tmp_namespace_scope,
            tmp_namespace,
        );
        let _tmp_namespace_scope = rt::guard(tmp_namespace_scope);
        rt::ok!(Self::DeclareSpecializedTypes(key));
        rt::ok!(TypeVisitor::MakeSignature(
            ret,
            GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::torque_declaration_const_b53fb(
                (*key).generic as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>
            )
        ));
    }

    pub unsafe fn SpecializeImplicit(key: *const SpecializationKey<GenericCallable>) -> *mut Callable {
        let body: __Cr_optional_15d95<*mut Statement> = GenericCallable::CallableBody((*key).generic);
        if !body.__Cr_to_bool_const_b2e93()
            && IntrinsicDeclaration::DynamicCast(
                GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::torque_declaration_const_b53fb(
                    (*key).generic as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>,
                ) as *mut AstNode,
            )
            .is_null()
        {
            {
                ReportError_i8_array_ref_66da(
                    c"missing specialization of ".as_ptr() as *const [i8; 27],
                    GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::name(
                        (*key).generic as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>,
                    ),
                    c" with types <".as_ptr() as *const [i8; 14],
                    &raw const (*key).specialized_types,
                    c"> declared at ".as_ptr() as *const [i8; 15],
                    &mut Declarable::Position((*key).generic as *const Declarable),
                );
                return rt::nothing();
            };
        }
        rt::local!(requester, SpecializationRequester);
        {
            rt::temp!(t_1, string);
            SpecializationRequester::ctor_SourcePosition(
                requester,
                *ContextualVariable::<CurrentSourcePosition, SourcePosition>::base_Get_1eb56(),
                *ContextualVariable::<CurrentScope, *mut Scope>::base_Get_20bd7(),
                {
                    string::ctor_0(t_1.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
            );
        }
        let _requester = rt::guard(requester);
        rt::local!(generic_scope, ContextualVariable_Scope<CurrentScope, *mut Scope>);
        ContextualVariable_Scope::<CurrentScope, *mut Scope>::ctor_Scope_ptr_ref(
            generic_scope,
            Declarable::ParentScope((*key).generic as *const Declarable),
        );
        let _generic_scope = rt::guard(generic_scope);
        let result: *mut Callable = rt::ok!(Self::Specialize(
            key,
            GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::torque_declaration_const_b53fb(
                (*key).generic as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>
            ),
            __Cr_optional_15d95::<*const SpecializationDeclaration>::__Cr_new_nullopt_t_f9edb(nullopt),
            body,
            *ContextualVariable::<CurrentSourcePosition, SourcePosition>::base_Get_1eb56()
        ));
        Declarable::SetIsUserDefined(result as *mut Declarable, false);
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*requester).name, Callable::ReadableName(result));
        Scope::SetSpecializationRequester(result as *mut Scope, requester);
        rt::local!(callable_scope, ContextualVariable_Scope<CurrentScope, *mut Scope>);
        ContextualVariable_Scope::<CurrentScope, *mut Scope>::base_ctor_T_39_a03a3::<Callable>(callable_scope, result);
        let _callable_scope = rt::guard(callable_scope);
        rt::ok!(Self::DeclareSpecializedTypes(key));
        result
    }

    pub unsafe fn Specialize(
        key: *const SpecializationKey<GenericCallable>,
        declaration: *mut CallableDeclaration,
        mut explicit_specialization: __Cr_optional_15d95<*const SpecializationDeclaration>,
        mut body: __Cr_optional_15d95<*mut Statement>,
        mut position: SourcePosition,
    ) -> *mut Callable {
        rt::local!(pos_scope, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
        ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
            pos_scope,
            &raw mut position,
        );
        let _pos_scope = rt::guard(pos_scope);
        let generic_parameter_count: usize = GenericParameters::size(GenericDeclarable::<
            *mut Callable,
            *mut GenericCallableDeclaration,
        >::torque_generic_parameters_const_cb39d(
            (*key).generic as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>,
        ));
        if generic_parameter_count != vector_const_Type_ptr::size(&raw const (*key).specialized_types) {
            rt::local!(stream, stringstream);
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
                );
            }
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
        if GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::torque_GetSpecialization_vector_const_Type_ptr_ref_const_07010((*key).generic as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>, &raw const (*key).specialized_types).__Cr_to_bool_const_b2e93() {
            { ReportError_i8_array_ref_7f49(c"cannot redeclare specialization of ".as_ptr() as *const [i8; 36], GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::name((*key).generic as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>), c" with types <".as_ptr() as *const [i8; 14], &raw const (*key).specialized_types, c">".as_ptr() as *const [i8; 2]); return rt::nothing() };
        }
        rt::local!(type_signature, Signature);
        if explicit_specialization.__Cr_to_bool_const_b2e93() {
            rt::ok!(TypeVisitor::MakeSignature(
                type_signature,
                *__Cr_optional_15d95::<*const SpecializationDeclaration>::__Cr_op_deref_67575(
                    &raw mut explicit_specialization
                ) as *const CallableDeclaration
            ));
        } else {
            rt::ok!(Self::MakeSpecializedSignature(type_signature, key));
        }
        let _type_signature = rt::guard(type_signature);
        rt::local!(generated_name, string);
        rt::ok!(Declarations::GetGeneratedCallableName(
            generated_name,
            &raw const (*(*declaration).name).value,
            &raw const (*key).specialized_types
        ));
        let _generated_name = rt::guard(generated_name);
        rt::local!(readable_name, stringstream);
        stringstream::ctor(readable_name);
        let _readable_name = rt::guard(readable_name);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                (readable_name as *mut u8).add(16) as *mut ostream,
                &raw const (*(*declaration).name).value,
            ),
            c"<".as_ptr(),
        );
        let mut first = true;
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
        let callable: *mut Callable = if !MacroDeclaration::DynamicCast(declaration as *mut AstNode).is_null() {
            {
                rt::temp!(t_4, string);
                rt::temp!(t_5, string);
                rt::temp!(t_6, Signature);
                rt::ok!(Declarations::CreateTorqueMacro(
                    {
                        string::__Cr_ctor_string_ref_366d5(t_4.p(), generated_name);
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
                    __Cr_optional_15d95::<*mut Statement>::__Cr_new_T_389_124fd(
                        *__Cr_optional_15d95::<*mut Statement>::__Cr_op_deref_67575(&raw mut body)
                    ),
                    true
                )) as *mut Callable
            }
        } else if !IntrinsicDeclaration::DynamicCast(declaration as *mut AstNode).is_null() {
            rt::ok!(Declarations::CreateIntrinsic(&raw const (*(*declaration).name).value, type_signature))
                as *mut Callable
        } else {
            let builtin: *mut BuiltinDeclaration = BuiltinDeclaration::cast(declaration as *mut AstNode);
            let mut use_counter_name: __Cr_optional_695cf<string, __optional_move_base_string_0> =
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_new_5e35f();
            let _use_counter_name = rt::guard(&raw mut use_counter_name);
            let torque_builtin: *mut TorqueBuiltinDeclaration =
                TorqueBuiltinDeclaration::DynamicCast(builtin as *mut AstNode);
            if !torque_builtin.is_null() {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_assign_optional_string_ref_956fb(
                    &raw mut use_counter_name,
                    &raw const (*torque_builtin).use_counter_name,
                );
            } else {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_assign_nullopt_t_8daeb(
                    &raw mut use_counter_name,
                    nullopt,
                );
            }
            {
                rt::temp!(t_7, string);
                rt::temp!(t_8, string);
                rt::temp!(t_9, Signature);
                rt::temp!(t_10, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                rt::ok!(Self::CreateBuiltin(
                    builtin,
                    {
                        GlobalContext::MakeUniqueName(t_7.p(), generated_name);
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
                        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_c1eb7(t_10.p(), &raw const use_counter_name);
                        t_10.live()
                    },
                    __Cr_optional_15d95::<*mut Statement>::__Cr_new_T_389_124fd(
                        *__Cr_optional_15d95::<*mut Statement>::__Cr_op_deref_67575(&raw mut body)
                    )
                )) as *mut Callable
            }
        };
        Declarable::SetIdentifierPosition(
            callable as *mut Declarable,
            if explicit_specialization.__Cr_to_bool_const_b2e93() {
                &raw mut (*(**__Cr_optional_15d95::<*const SpecializationDeclaration>::__Cr_op_deref_67575(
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
        if GlobalContext::collect_kythe_data() && Intrinsic::DynamicCast(callable as *mut Declarable).is_null() {
            KytheData::AddFunctionDefinition(callable);
        }
        rt::ok!(GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::AddSpecialization_Callable_ptr(
            (*key).generic as *mut GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>,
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
            let declarable: *mut Declarable = (*vector_unique_ptr_Declarable::op_index_const(all_declarables, i)).get();
            let alias = TypeAlias::DynamicCast(declarable) as *const TypeAlias;
            if !alias.is_null() {
                rt::local!(scope_activator, ContextualVariable_Scope<CurrentScope, *mut Scope>);
                ContextualVariable_Scope::<CurrentScope, *mut Scope>::ctor_Scope_ptr_ref(
                    scope_activator,
                    Declarable::ParentScope(alias as *const Declarable),
                );
                let _scope_activator = rt::guard(scope_activator);
                rt::local!(position_activator, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
                ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
                    position_activator,
                    &mut Declarable::Position(alias as *const Declarable),
                );
                let _position_activator = rt::guard(position_activator);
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
        rt::local!(current_namespace, ContextualVariable_Scope<CurrentScope, *mut Scope>);
        ContextualVariable_Scope::<CurrentScope, *mut Scope>::base_ctor_T_39_a03a3::<Namespace>(
            current_namespace,
            GlobalContext::GetDefaultNamespace(),
        );
        let _current_namespace = rt::guard(current_namespace);
        let range_1: *mut vector_Declaration_ptr = Ast::declarations(ast);
        for child in rt::values(vector_Declaration_ptr::begin(range_1).__i_, vector_Declaration_ptr::end(range_1).__i_)
        {
            rt::ok!(Self::Predeclare_Declaration_ptr(child));
        }
    }

    #[inline]
    pub unsafe fn Predeclare_NamespaceDeclaration_ptr(decl: *mut NamespaceDeclaration) {
        rt::local!(current_scope, ContextualVariable_Scope<CurrentScope, *mut Scope>);
        ContextualVariable_Scope::<CurrentScope, *mut Scope>::base_ctor_T_39_a03a3::<Namespace>(
            current_scope,
            rt::ok!(GetOrCreateNamespace(&raw const (*decl).name)),
        );
        let _current_scope = rt::guard(current_scope);
        for child in rt::values(
            vector_Declaration_ptr::begin(&raw mut (*decl).declarations).__i_,
            vector_Declaration_ptr::end(&raw mut (*decl).declarations).__i_,
        ) {
            rt::ok!(Self::Predeclare_Declaration_ptr(child));
        }
    }

    #[inline]
    pub unsafe fn Predeclare_TypeDeclaration_ptr(decl: *mut TypeDeclaration) {
        let alias: *mut TypeAlias = rt::ok!(Declarations::PredeclareTypeAlias((*decl).name, decl, false));
        Declarable::SetPosition(alias as *mut Declarable, &raw const (*decl).base.base.pos);
        Declarable::SetIdentifierPosition(alias as *mut Declarable, &raw const (*(*decl).name).base.pos);
        if GlobalContext::collect_kythe_data() {
            KytheData::AddTypeDefinition(alias as *const Declarable);
        }
    }

    #[inline]
    pub unsafe fn Predeclare_StructDeclaration_ptr(decl: *mut StructDeclaration) {
        let alias: *mut TypeAlias =
            rt::ok!(Declarations::PredeclareTypeAlias((*decl).base.name, decl as *mut TypeDeclaration, false));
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
        rt::local!(current_namespace, ContextualVariable_Scope<CurrentScope, *mut Scope>);
        ContextualVariable_Scope::<CurrentScope, *mut Scope>::base_ctor_T_39_a03a3::<Namespace>(
            current_namespace,
            GlobalContext::GetDefaultNamespace(),
        );
        let _current_namespace = rt::guard(current_namespace);
        let range_1: *mut vector_Declaration_ptr = Ast::declarations(ast);
        for child in rt::values(vector_Declaration_ptr::begin(range_1).__i_, vector_Declaration_ptr::end(range_1).__i_)
        {
            rt::ok!(Self::Visit_Declaration_ptr(child));
        }
    }

    #[inline]
    pub unsafe fn Visit_NamespaceDeclaration_ptr(decl: *mut NamespaceDeclaration) {
        rt::local!(current_scope, ContextualVariable_Scope<CurrentScope, *mut Scope>);
        ContextualVariable_Scope::<CurrentScope, *mut Scope>::base_ctor_T_39_a03a3::<Namespace>(
            current_scope,
            rt::ok!(GetOrCreateNamespace(&raw const (*decl).name)),
        );
        let _current_scope = rt::guard(current_scope);
        for child in rt::values(
            vector_Declaration_ptr::begin(&raw mut (*decl).declarations).__i_,
            vector_Declaration_ptr::end(&raw mut (*decl).declarations).__i_,
        ) {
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
