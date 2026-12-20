// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/declarations.cc, src/torque/declarations.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_string;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_3740, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, string,
};
use crate::src::torque::ast::{
    Expression, GenericCallableDeclaration, GenericTypeDeclaration, Identifier, Statement, TypeDeclaration,
};
use crate::src::torque::copies::lib::__memory::unique_ptr::{
    make_unique_Namespace_string_ref_0, unique_ptr_Builtin, unique_ptr_ExternConstant, unique_ptr_ExternMacro,
    unique_ptr_GenericCallable, unique_ptr_GenericType, unique_ptr_Intrinsic, unique_ptr_Method, unique_ptr_Namespace,
    unique_ptr_NamespaceConstant, unique_ptr_RuntimeFunction, unique_ptr_TorqueMacro, unique_ptr_TypeAlias,
};
use crate::src::torque::copies::lib::__optional::optional::{
    optional_Builtin_ptr, optional_GenericType_ptr, optional_Statement_ptr, optional_const_Type_ptr,
};
use crate::src::torque::copies::lib::__vector::comparison::op_eq_const_Type_ptr_2185;
use crate::src::torque::copies::lib::__vector::vector::{
    vector_Builtin_ptr, vector_Declarable_ptr, vector_GenericCallable_ptr, vector_GenericType_ptr, vector_Macro_ptr,
    vector_Namespace_ptr, vector_RuntimeFunction_ptr, vector_TypeAlias_ptr, vector_Value_ptr, vector_const_Type_ptr,
    vector_unique_ptr_Declarable,
};
use crate::src::torque::copies::src::base::contextual::ContextualVariable_CurrentScope_Scope_ptr;
use crate::src::torque::copies::src::base::flags::Flags_Flag_i32;
use crate::src::torque::declarable::{
    Builtin, Builtin_Kind, Callable, Declarable, ExternConstant, ExternMacro, GenericCallable, GenericType, Intrinsic,
    Macro, Method, Namespace, NamespaceConstant, QualifiedName, RuntimeFunction, Scope, TorqueMacro, TypeAlias, Value,
    op_shl_QualifiedName_ref,
};
use crate::src::torque::global_context::{
    GlobalContext, RegisterDeclarable_Builtin, RegisterDeclarable_ExternConstant, RegisterDeclarable_ExternMacro,
    RegisterDeclarable_GenericCallable, RegisterDeclarable_GenericType, RegisterDeclarable_Intrinsic,
    RegisterDeclarable_Method, RegisterDeclarable_Namespace, RegisterDeclarable_NamespaceConstant,
    RegisterDeclarable_RuntimeFunction, RegisterDeclarable_TorqueMacro, RegisterDeclarable_TypeAlias,
};
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::types::{AggregateType, BuiltinPointerType, Signature, Type};
use crate::src::torque::utils::{
    ReportError_i8_array_ref_0023, ReportError_i8_array_ref_082e, ReportError_i8_array_ref_5891,
    ReportError_i8_array_ref_63bb, ReportError_i8_array_ref_67e4, ReportError_i8_array_ref_7c34,
    ReportError_i8_array_ref_8383, ReportError_i8_array_ref_f7f8, ReportError_string,
};

pub unsafe fn EnsureNonempty_GenericCallable_ptr(
    ret: *mut vector_GenericCallable_ptr,
    list: *mut vector_GenericCallable_ptr,
    name: *const string,
    mut kind: *const i8,
) {
    if vector_GenericCallable_ptr::empty(list) {
        {
            ReportError_i8_array_ref_67e4(
                c"there is no ".as_ptr() as *const [i8; 13],
                &raw mut kind,
                c" named ".as_ptr() as *const [i8; 8],
                name,
            );
            return rt::nothing();
        };
    }
    *ret = vector_GenericCallable_ptr::new_vector_GenericCallable_ptr_ref(list);
}

pub unsafe fn EnsureUnique_Builtin_ptr_string(
    list: *const vector_Builtin_ptr,
    name: *const string,
    mut kind: *const i8,
) -> *mut Builtin {
    if vector_Builtin_ptr::empty(list) {
        {
            ReportError_i8_array_ref_67e4(
                c"there is no ".as_ptr() as *const [i8; 13],
                &raw mut kind,
                c" named ".as_ptr() as *const [i8; 8],
                name,
            );
            return rt::nothing();
        };
    }
    if vector_Builtin_ptr::size(list) >= 2 {
        {
            ReportError_i8_array_ref_63bb(
                c"ambiguous reference to ".as_ptr() as *const [i8; 24],
                &raw mut kind,
                c" ".as_ptr() as *const [i8; 2],
                name,
            );
            return rt::nothing();
        };
    }
    *vector_Builtin_ptr::front(list)
}

pub unsafe fn EnsureUnique_ed8c(
    list: *const vector_GenericCallable_ptr,
    name: *const QualifiedName,
    mut kind: *const i8,
) -> *mut GenericCallable {
    if vector_GenericCallable_ptr::empty(list) {
        {
            ReportError_i8_array_ref_7c34(
                c"there is no ".as_ptr() as *const [i8; 13],
                &raw mut kind,
                c" named ".as_ptr() as *const [i8; 8],
                name,
            );
            return rt::nothing();
        };
    }
    if vector_GenericCallable_ptr::size(list) >= 2 {
        {
            ReportError_i8_array_ref_0023(
                c"ambiguous reference to ".as_ptr() as *const [i8; 24],
                &raw mut kind,
                c" ".as_ptr() as *const [i8; 2],
                name,
            );
            return rt::nothing();
        };
    }
    *vector_GenericCallable_ptr::front(list)
}

pub unsafe fn EnsureUnique_GenericType_ptr_string(
    list: *const vector_GenericType_ptr,
    name: *const string,
    mut kind: *const i8,
) -> *mut GenericType {
    if vector_GenericType_ptr::empty(list) {
        {
            ReportError_i8_array_ref_67e4(
                c"there is no ".as_ptr() as *const [i8; 13],
                &raw mut kind,
                c" named ".as_ptr() as *const [i8; 8],
                name,
            );
            return rt::nothing();
        };
    }
    if vector_GenericType_ptr::size(list) >= 2 {
        {
            ReportError_i8_array_ref_63bb(
                c"ambiguous reference to ".as_ptr() as *const [i8; 24],
                &raw mut kind,
                c" ".as_ptr() as *const [i8; 2],
                name,
            );
            return rt::nothing();
        };
    }
    *vector_GenericType_ptr::front(list)
}

pub unsafe fn EnsureUnique_GenericType_ptr_QualifiedName(
    list: *const vector_GenericType_ptr,
    name: *const QualifiedName,
    mut kind: *const i8,
) -> *mut GenericType {
    if vector_GenericType_ptr::empty(list) {
        {
            ReportError_i8_array_ref_7c34(
                c"there is no ".as_ptr() as *const [i8; 13],
                &raw mut kind,
                c" named ".as_ptr() as *const [i8; 8],
                name,
            );
            return rt::nothing();
        };
    }
    if vector_GenericType_ptr::size(list) >= 2 {
        {
            ReportError_i8_array_ref_0023(
                c"ambiguous reference to ".as_ptr() as *const [i8; 24],
                &raw mut kind,
                c" ".as_ptr() as *const [i8; 2],
                name,
            );
            return rt::nothing();
        };
    }
    *vector_GenericType_ptr::front(list)
}

pub unsafe fn EnsureUnique_TypeAlias_ptr_QualifiedName(
    list: *const vector_TypeAlias_ptr,
    name: *const QualifiedName,
    mut kind: *const i8,
) -> *mut TypeAlias {
    if vector_TypeAlias_ptr::empty(list) {
        {
            ReportError_i8_array_ref_7c34(
                c"there is no ".as_ptr() as *const [i8; 13],
                &raw mut kind,
                c" named ".as_ptr() as *const [i8; 8],
                name,
            );
            return rt::nothing();
        };
    }
    if vector_TypeAlias_ptr::size(list) >= 2 {
        {
            ReportError_i8_array_ref_0023(
                c"ambiguous reference to ".as_ptr() as *const [i8; 24],
                &raw mut kind,
                c" ".as_ptr() as *const [i8; 2],
                name,
            );
            return rt::nothing();
        };
    }
    *vector_TypeAlias_ptr::front(list)
}

pub unsafe fn EnsureUnique_Value_ptr_QualifiedName(
    list: *const vector_Value_ptr,
    name: *const QualifiedName,
    mut kind: *const i8,
) -> *mut Value {
    if vector_Value_ptr::empty(list) {
        {
            ReportError_i8_array_ref_7c34(
                c"there is no ".as_ptr() as *const [i8; 13],
                &raw mut kind,
                c" named ".as_ptr() as *const [i8; 8],
                name,
            );
            return rt::nothing();
        };
    }
    if vector_Value_ptr::size(list) >= 2 {
        {
            ReportError_i8_array_ref_0023(
                c"ambiguous reference to ".as_ptr() as *const [i8; 24],
                &raw mut kind,
                c" ".as_ptr() as *const [i8; 2],
                name,
            );
            return rt::nothing();
        };
    }
    *vector_Value_ptr::front(list)
}

pub unsafe fn CheckAlreadyDeclared_RuntimeFunction(name: *const string, new_type: *const i8) {
    let mut declarations = rt::room!(vector_RuntimeFunction_ptr);
    {
        rt::temp!(t_3, string);
        rt::temp!(t_2, QualifiedName);
        rt::temp!(t_1, vector_Declarable_ptr);
        FilterDeclarables_RuntimeFunction(&raw mut declarations, {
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
    let _declarations = rt::guard(&raw mut declarations);
    if !vector_RuntimeFunction_ptr::empty(&raw const declarations) {
        let mut scope = *ContextualVariable_CurrentScope_Scope_ptr::Get();
        {
            ReportError_i8_array_ref_082e(
                c"cannot redeclare ".as_ptr() as *const [i8; 18],
                name,
                c" (type ".as_ptr() as *const [i8; 8],
                new_type,
                &raw mut scope,
                c")".as_ptr() as *const [i8; 2],
            );
            return rt::nothing();
        };
    }
}

pub unsafe fn CheckAlreadyDeclared_TypeAlias(name: *const string, new_type: *const i8) {
    let mut declarations = rt::room!(vector_TypeAlias_ptr);
    {
        rt::temp!(t_3, string);
        rt::temp!(t_2, QualifiedName);
        rt::temp!(t_1, vector_Declarable_ptr);
        FilterDeclarables_TypeAlias(&raw mut declarations, {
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
    let _declarations = rt::guard(&raw mut declarations);
    if !vector_TypeAlias_ptr::empty(&raw const declarations) {
        let mut scope = *ContextualVariable_CurrentScope_Scope_ptr::Get();
        {
            ReportError_i8_array_ref_082e(
                c"cannot redeclare ".as_ptr() as *const [i8; 18],
                name,
                c" (type ".as_ptr() as *const [i8; 8],
                new_type,
                &raw mut scope,
                c")".as_ptr() as *const [i8; 2],
            );
            return rt::nothing();
        };
    }
}

pub unsafe fn CheckAlreadyDeclared_Value(name: *const string, new_type: *const i8) {
    let mut declarations = rt::room!(vector_Value_ptr);
    {
        rt::temp!(t_3, string);
        rt::temp!(t_2, QualifiedName);
        rt::temp!(t_1, vector_Declarable_ptr);
        FilterDeclarables_Value(&raw mut declarations, {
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
    let _declarations = rt::guard(&raw mut declarations);
    if !vector_Value_ptr::empty(&raw const declarations) {
        let mut scope = *ContextualVariable_CurrentScope_Scope_ptr::Get();
        {
            ReportError_i8_array_ref_082e(
                c"cannot redeclare ".as_ptr() as *const [i8; 18],
                name,
                c" (type ".as_ptr() as *const [i8; 8],
                new_type,
                &raw mut scope,
                c")".as_ptr() as *const [i8; 2],
            );
            return rt::nothing();
        };
    }
}

impl Declarations {
    pub unsafe fn LookupGlobalScope(ret: *mut vector_Declarable_ptr, name: *const QualifiedName) {
        rt::ok!(Scope::Lookup(ret, GlobalContext::GetDefaultNamespace() as *mut Scope, name));
        let _d = rt::guard(ret);
        if vector_Declarable_ptr::__Cr_empty_const_d5d17(ret) {
            rt::large!(s, stringstream);
            stringstream::ctor(s);
            let _s = rt::guard(s);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_QualifiedName_ref(
                    op_shl_char_traits_i8_i8_ptr((s as *mut u8).add(16) as *mut ostream, c"cannot find \"".as_ptr()),
                    name,
                ),
                c"\" in global scope".as_ptr(),
            );
            {
                rt::temp!(t_1, string);
                {
                    ReportError_string({
                        stringstream::str__const(t_1.p(), s);
                        t_1.live()
                    });
                    return rt::nothing();
                }
            }
        }
        _d.forget();
    }

    pub unsafe fn LookupTypeAlias(name: *const QualifiedName) -> *const TypeAlias {
        let declaration: *mut TypeAlias = {
            rt::temp!(t_2, vector_Declarable_ptr);
            rt::temp!(t_1, vector_TypeAlias_ptr);
            rt::ok!(EnsureUnique_TypeAlias_ptr_QualifiedName(
                {
                    FilterDeclarables_TypeAlias(t_1.p(), {
                        rt::ok!(Self::Lookup(t_2.p(), name));
                        t_2.live()
                    });
                    t_1.live()
                },
                name,
                c"type".as_ptr()
            ))
        };
        declaration
    }

    pub unsafe fn LookupType_QualifiedName_ref(name: *const QualifiedName) -> *const Type {
        TypeAlias::type_(Self::LookupTypeAlias(name))
    }

    pub unsafe fn LookupType(name: *const Identifier) -> *const Type {
        let alias: *const TypeAlias = {
            rt::temp!(t_2, string);
            rt::temp!(t_1, QualifiedName);
            rt::ok!(Self::LookupTypeAlias({
                QualifiedName::ctor(t_1.p(), {
                    string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const (*name).value);
                    t_2.live()
                });
                t_1.live()
            }))
        };
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::AddDefinition((*name).base.pos, TypeAlias::GetDeclarationPosition(alias));
        }
        rt::ok!(TypeAlias::type_(alias))
    }

    pub unsafe fn TryLookupType(name: *const QualifiedName) -> optional_const_Type_ptr {
        let mut decls = rt::room!(vector_TypeAlias_ptr);
        {
            rt::temp!(t_1, vector_Declarable_ptr);
            FilterDeclarables_TypeAlias(&raw mut decls, {
                rt::ok!(Self::TryLookup(t_1.p(), name));
                t_1.live()
            });
        }
        let _decls = rt::guard(&raw mut decls);
        if vector_TypeAlias_ptr::empty(&raw const decls) {
            return optional_const_Type_ptr::new_nullopt_t(nullopt);
        }
        optional_const_Type_ptr::new_const_Type_ptr_0(rt::ok!(TypeAlias::type_(rt::ok!(
            EnsureUnique_TypeAlias_ptr_QualifiedName(&raw const decls, name, c"type".as_ptr())
        ))))
    }

    pub unsafe fn LookupGlobalType(name: *const QualifiedName) -> *const Type {
        let declaration: *mut TypeAlias = {
            rt::temp!(t_2, vector_Declarable_ptr);
            rt::temp!(t_1, vector_TypeAlias_ptr);
            rt::ok!(EnsureUnique_TypeAlias_ptr_QualifiedName(
                {
                    FilterDeclarables_TypeAlias(t_1.p(), {
                        rt::ok!(Self::LookupGlobalScope(t_2.p(), name));
                        t_2.live()
                    });
                    t_1.live()
                },
                name,
                c"type".as_ptr()
            ))
        };
        rt::ok!(TypeAlias::type_(declaration))
    }

    pub unsafe fn FindSomeInternalBuiltinWithType(type_: *const BuiltinPointerType) -> *mut Builtin {
        let range_1: *const vector_unique_ptr_Declarable = GlobalContext::AllDeclarables();
        for declarable in rt::each(
            vector_unique_ptr_Declarable::begin(range_1).__i_,
            vector_unique_ptr_Declarable::end_const(range_1).__i_,
        ) {
            let builtin = Builtin::DynamicCast((*declarable).get());
            if !builtin.is_null() {
                if !Callable::IsExternal(builtin as *const Callable)
                    && Builtin::kind(builtin) as i32 == Builtin::kStub as i32
                    && (*Callable::signature(builtin as *const Callable)).return_type
                        == BuiltinPointerType::return_type(type_)
                    && op_eq_const_Type_ptr_2185(
                        &raw const (*Callable::signature(builtin as *const Callable)).parameter_types.types,
                        BuiltinPointerType::parameter_types(type_),
                    )
                {
                    return builtin;
                }
            }
        }
        std::ptr::null_mut::<Builtin>()
    }

    pub unsafe fn LookupValue(name: *const QualifiedName) -> *mut Value {
        rt::temp!(t_2, vector_Declarable_ptr);
        rt::temp!(t_1, vector_Value_ptr);
        rt::ok!(EnsureUnique_Value_ptr_QualifiedName(
            {
                FilterDeclarables_Value(t_1.p(), {
                    rt::ok!(Self::Lookup(t_2.p(), name));
                    t_2.live()
                });
                t_1.live()
            },
            name,
            c"value".as_ptr()
        ))
    }

    pub unsafe fn TryLookupMacro(name: *const string, types: *const vector_const_Type_ptr) -> *mut Macro {
        let mut macros = rt::room!(vector_Macro_ptr);
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, QualifiedName);
            rt::ok!(Self::TryLookup_Macro(&raw mut macros, {
                QualifiedName::ctor(t_1.p(), {
                    string::__Cr_ctor_string_ref_366d5(t_2.p(), name);
                    t_2.live()
                });
                t_1.live()
            }));
        }
        let _macros = rt::guard(&raw mut macros);
        for m in rt::each(vector_Macro_ptr::begin(&raw mut macros).__i_, vector_Macro_ptr::end(&raw mut macros).__i_) {
            let mut signature_types = rt::room!(vector_const_Type_ptr);
            Signature::GetExplicitTypes(&raw mut signature_types, Callable::signature(*m as *const Callable));
            let _signature_types = rt::guard(&raw mut signature_types);
            if op_eq_const_Type_ptr_2185(&raw const signature_types, types)
                && !(*Callable::signature(*m as *const Callable)).parameter_types.var_args
            {
                return *m;
            }
        }
        std::ptr::null_mut::<Macro>()
    }

    pub unsafe fn TryLookupBuiltin(name: *const QualifiedName) -> optional_Builtin_ptr {
        let mut builtins = rt::room!(vector_Builtin_ptr);
        rt::ok!(Self::TryLookup_Builtin(&raw mut builtins, name));
        let _builtins = rt::guard(&raw mut builtins);
        if vector_Builtin_ptr::empty(&raw const builtins) {
            return optional_Builtin_ptr::new(nullopt);
        }
        optional_Builtin_ptr::new_Builtin_ptr_0(rt::ok!(EnsureUnique_Builtin_ptr_string(
            &raw const builtins,
            &raw const (*name).name,
            c"builtin".as_ptr()
        )))
    }

    pub unsafe fn LookupGeneric(ret: *mut vector_GenericCallable_ptr, name: *const string) {
        {
            rt::temp!(t_4, string);
            rt::temp!(t_3, QualifiedName);
            rt::temp!(t_2, vector_Declarable_ptr);
            rt::temp!(t_1, vector_GenericCallable_ptr);
            rt::ok!(EnsureNonempty_GenericCallable_ptr(
                ret,
                {
                    FilterDeclarables_GenericCallable(t_1.p(), {
                        rt::ok!(Self::Lookup(t_2.p(), {
                            QualifiedName::ctor(t_3.p(), {
                                string::__Cr_ctor_string_ref_366d5(t_4.p(), name);
                                t_4.live()
                            });
                            t_3.live()
                        }));
                        t_2.live()
                    });
                    t_1.live()
                },
                name,
                c"generic callable".as_ptr()
            ));
        }
    }

    pub unsafe fn LookupUniqueGeneric(name: *const QualifiedName) -> *mut GenericCallable {
        rt::temp!(t_2, vector_Declarable_ptr);
        rt::temp!(t_1, vector_GenericCallable_ptr);
        rt::ok!(EnsureUnique_ed8c(
            {
                FilterDeclarables_GenericCallable(t_1.p(), {
                    rt::ok!(Self::Lookup(t_2.p(), name));
                    t_2.live()
                });
                t_1.live()
            },
            name,
            c"generic callable".as_ptr()
        ))
    }

    pub unsafe fn LookupUniqueGenericType(name: *const QualifiedName) -> *mut GenericType {
        rt::temp!(t_2, vector_Declarable_ptr);
        rt::temp!(t_1, vector_GenericType_ptr);
        rt::ok!(EnsureUnique_GenericType_ptr_QualifiedName(
            {
                FilterDeclarables_GenericType(t_1.p(), {
                    rt::ok!(Self::Lookup(t_2.p(), name));
                    t_2.live()
                });
                t_1.live()
            },
            name,
            c"generic type".as_ptr()
        ))
    }

    pub unsafe fn LookupGlobalUniqueGenericType(name: *const string) -> *mut GenericType {
        rt::temp!(t_4, string);
        rt::temp!(t_3, QualifiedName);
        rt::temp!(t_2, vector_Declarable_ptr);
        rt::temp!(t_1, vector_GenericType_ptr);
        rt::ok!(EnsureUnique_GenericType_ptr_string(
            {
                FilterDeclarables_GenericType(t_1.p(), {
                    rt::ok!(Self::LookupGlobalScope(t_2.p(), {
                        QualifiedName::ctor(t_3.p(), {
                            string::__Cr_ctor_string_ref_366d5(t_4.p(), name);
                            t_4.live()
                        });
                        t_3.live()
                    }));
                    t_2.live()
                });
                t_1.live()
            },
            name,
            c"generic type".as_ptr()
        ))
    }

    pub unsafe fn TryLookupGenericType(name: *const QualifiedName) -> optional_GenericType_ptr {
        let mut results = rt::room!(vector_GenericType_ptr);
        rt::ok!(Self::TryLookup_GenericType(&raw mut results, name));
        let _results = rt::guard(&raw mut results);
        if vector_GenericType_ptr::empty(&raw const results) {
            return optional_GenericType_ptr::new(nullopt);
        }
        optional_GenericType_ptr::new_GenericType_ptr_0(rt::ok!(EnsureUnique_GenericType_ptr_string(
            &raw const results,
            &raw const (*name).name,
            c"generic type".as_ptr()
        )))
    }

    pub unsafe fn DeclareNamespace(name: *const string) -> *mut Namespace {
        Self::Declare_Namespace(name, make_unique_Namespace_string_ref_0(name))
    }

    pub unsafe fn DeclareType(name: *const Identifier, type_: *const Type) -> *mut TypeAlias {
        rt::ok!(CheckAlreadyDeclared_TypeAlias(&raw const (*name).value, c"type".as_ptr()));
        Self::Declare_TypeAlias(
            &raw const (*name).value,
            unique_ptr_TypeAlias::new_default_delete_TypeAlias_0({
                let p_1 = rt::operator_new(size_of::<TypeAlias>()) as *mut TypeAlias;
                TypeAlias::ctor(p_1, type_, true, (*name).base.pos);
                p_1
            }),
        )
    }

    pub unsafe fn PredeclareTypeAlias(
        name: *const Identifier,
        type_: *mut TypeDeclaration,
        redeclaration: bool,
    ) -> *mut TypeAlias {
        rt::ok!(CheckAlreadyDeclared_TypeAlias(&raw const (*name).value, c"type".as_ptr()));
        let mut alias_ptr = unique_ptr_TypeAlias::new_default_delete_TypeAlias_0({
            let p_1 = rt::operator_new(size_of::<TypeAlias>()) as *mut TypeAlias;
            TypeAlias::ctor_TypeDeclaration_ptr(p_1, type_, redeclaration, (*name).base.pos);
            p_1
        });
        let _alias_ptr = rt::guard(&raw mut alias_ptr);
        Self::Declare_TypeAlias(&raw const (*name).value, unique_ptr_TypeAlias::new(&raw mut alias_ptr))
    }

    pub unsafe fn CreateTorqueMacro(
        external_name: *mut string,
        readable_name: *mut string,
        exported_to_csa: bool,
        signature: *mut Signature,
        body: optional_Statement_ptr,
        is_user_defined: bool,
    ) -> *mut TorqueMacro {
        {
            rt::temp!(t_1, string);
            string::__Cr_op_assign_string_ref_7549b(external_name, {
                GlobalContext::MakeUniqueName(t_1.p(), external_name);
                t_1.live()
            })
        };
        {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            RegisterDeclarable_TorqueMacro(unique_ptr_TorqueMacro::new_default_delete_TorqueMacro_0({
                let p_2 = rt::operator_new(size_of::<TorqueMacro>()) as *mut TorqueMacro;
                let _part = rt::on_throw(|| rt::operator_delete(p_2 as *mut rt::c_void));
                rt::ok!(TorqueMacro::ctor(
                    p_2,
                    {
                        string::__Cr_ctor_string_ref_c350e(t_3.p(), external_name);
                        t_3.live()
                    },
                    {
                        string::__Cr_ctor_string_ref_c350e(t_4.p(), readable_name);
                        t_4.live()
                    },
                    signature,
                    body,
                    is_user_defined,
                    exported_to_csa
                ));
                p_2
            }))
        }
    }

    pub unsafe fn CreateExternMacro(
        name: *mut string,
        external_assembler_name: *mut string,
        signature: *mut Signature,
    ) -> *mut ExternMacro {
        rt::temp!(t_2, string);
        rt::large_temp!(t_3, Signature);
        RegisterDeclarable_ExternMacro(unique_ptr_ExternMacro::new_default_delete_ExternMacro_0({
            let p_1 = rt::operator_new(size_of::<ExternMacro>()) as *mut ExternMacro;
            let _part = rt::on_throw(|| rt::operator_delete(p_1 as *mut rt::c_void));
            rt::ok!(ExternMacro::ctor(
                p_1,
                name,
                {
                    string::__Cr_ctor_string_ref_c350e(t_2.p(), external_assembler_name);
                    t_2.live()
                },
                {
                    Signature::torque_ctor_Signature_ref_a6f5d(t_3.p(), signature);
                    t_3.live()
                }
            ));
            p_1
        }))
    }

    pub unsafe fn DeclareMacro(
        name: *const string,
        accessible_from_csa: bool,
        external_assembler_name: *mut optional_string,
        signature: *const Signature,
        body: optional_Statement_ptr,
        op: *mut optional_string,
        is_user_defined: bool,
    ) -> *mut Macro {
        let existing_macro: *mut Macro = {
            rt::temp!(t_1, vector_const_Type_ptr);
            rt::ok!(Self::TryLookupMacro(name, {
                Signature::GetExplicitTypes(t_1.p(), signature);
                t_1.live()
            }))
        };
        if !existing_macro.is_null() {
            if Declarable::ParentScope(existing_macro as *const Declarable)
                == *ContextualVariable_CurrentScope_Scope_ptr::Get()
            {
                {
                    ReportError_i8_array_ref_8383(
                        c"cannot redeclare macro ".as_ptr() as *const [i8; 24],
                        name,
                        c" with identical explicit parameters".as_ptr() as *const [i8; 36],
                    );
                    return rt::nothing();
                };
            }
        }
        let mut macro_ = std::ptr::null_mut::<Macro>();
        if optional_string::__Cr_to_bool_const_cd2ea(external_assembler_name) {
            {
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::large_temp!(t_4, Signature);
                macro_ = rt::ok!(Self::CreateExternMacro(
                    {
                        string::__Cr_ctor_string_ref_366d5(t_2.p(), name);
                        t_2.live()
                    },
                    {
                        string::__Cr_ctor_string_ref_c350e(
                            t_3.p(),
                            optional_string::__Cr_op_deref_83742(external_assembler_name),
                        );
                        t_3.live()
                    },
                    {
                        Signature::torque_ctor_Signature_ref_a3ed6(t_4.p(), signature);
                        t_4.live()
                    }
                )) as *mut Macro;
            }
        } else {
            {
                rt::temp!(t_5, string);
                rt::temp!(t_6, string);
                rt::large_temp!(t_7, Signature);
                macro_ = rt::ok!(Self::CreateTorqueMacro(
                    {
                        string::__Cr_ctor_string_ref_366d5(t_5.p(), name);
                        t_5.live()
                    },
                    {
                        string::__Cr_ctor_string_ref_366d5(t_6.p(), name);
                        t_6.live()
                    },
                    accessible_from_csa,
                    {
                        Signature::torque_ctor_Signature_ref_a3ed6(t_7.p(), signature);
                        t_7.live()
                    },
                    body,
                    is_user_defined
                )) as *mut Macro;
            }
        }
        Self::Declare_Macro(name, macro_);
        if optional_string::__Cr_to_bool_const_cd2ea(op) {
            if {
                rt::temp!(t_8, vector_const_Type_ptr);
                !rt::ok!(Self::TryLookupMacro(optional_string::__Cr_op_deref_83742(op), {
                    Signature::GetExplicitTypes(t_8.p(), signature);
                    t_8.live()
                }))
                .is_null()
            } {
                {
                    ReportError_i8_array_ref_f7f8(
                        c"cannot redeclare operator ".as_ptr() as *const [i8; 27],
                        name,
                        c" with identical explicit parameters".as_ptr() as *const [i8; 36],
                    );
                    return rt::nothing();
                };
            }
            Self::DeclareOperator(optional_string::__Cr_op_deref_83742(op), macro_);
        }
        macro_
    }

    pub unsafe fn CreateMethod(
        container_type: *mut AggregateType,
        name: *const string,
        signature: *mut Signature,
        body: *mut Statement,
    ) -> *mut Method {
        let mut generated_name = rt::room!(string);
        {
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            GlobalContext::MakeUniqueName(&raw mut generated_name, {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_2.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"Method_".as_ptr(), {
                                    rt::ok!(Type::SimpleName(t_4.p(), container_type as *const Type));
                                    t_4.live()
                                });
                                t_3.live()
                            },
                            c"_".as_ptr(),
                        );
                        t_2.live()
                    },
                    name,
                );
                t_1.live()
            });
        }
        let _generated_name = rt::guard(&raw mut generated_name);
        let result: *mut Method = {
            rt::temp!(t_6, string);
            rt::temp!(t_7, string);
            RegisterDeclarable_Method(unique_ptr_Method::new_default_delete_Method_0({
                let p_5 = rt::operator_new(size_of::<Method>()) as *mut Method;
                let _part = rt::on_throw(|| rt::operator_delete(p_5 as *mut rt::c_void));
                rt::ok!(Method::ctor(
                    p_5,
                    container_type,
                    {
                        string::__Cr_ctor_string_ref_366d5(t_6.p(), &raw const generated_name);
                        t_6.live()
                    },
                    {
                        string::__Cr_ctor_string_ref_366d5(t_7.p(), name);
                        t_7.live()
                    },
                    signature,
                    body
                ));
                p_5
            }))
        };
        AggregateType::RegisterMethod(container_type, result);
        result
    }

    pub unsafe fn CreateIntrinsic(name: *const string, signature: *const Signature) -> *mut Intrinsic {
        let result: *mut Intrinsic = {
            rt::temp!(t_2, string);
            RegisterDeclarable_Intrinsic(unique_ptr_Intrinsic::new_default_delete_Intrinsic_0({
                let p_1 = rt::operator_new(size_of::<Intrinsic>()) as *mut Intrinsic;
                let _part = rt::on_throw(|| rt::operator_delete(p_1 as *mut rt::c_void));
                rt::ok!(Intrinsic::ctor(
                    p_1,
                    {
                        string::__Cr_ctor_string_ref_366d5(t_2.p(), name);
                        t_2.live()
                    },
                    signature
                ));
                p_1
            }))
        };
        result
    }

    pub unsafe fn DeclareIntrinsic(name: *const string, signature: *const Signature) -> *mut Intrinsic {
        let result = rt::ok!(Self::CreateIntrinsic(name, signature));
        Self::Declare_Intrinsic(name, result);
        result
    }

    pub unsafe fn CreateBuiltin(
        external_name: *mut string,
        readable_name: *mut string,
        kind: Builtin_Kind,
        flags: Flags_Flag_i32,
        signature: *mut Signature,
        use_counter_name: *mut optional_string,
        body: optional_Statement_ptr,
    ) -> *mut Builtin {
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, optional_string);
        RegisterDeclarable_Builtin(unique_ptr_Builtin::new_default_delete_Builtin_0({
            let p_1 = rt::operator_new(size_of::<Builtin>()) as *mut Builtin;
            Builtin::ctor(
                p_1,
                {
                    string::__Cr_ctor_string_ref_c350e(t_2.p(), external_name);
                    t_2.live()
                },
                {
                    string::__Cr_ctor_string_ref_c350e(t_3.p(), readable_name);
                    t_3.live()
                },
                kind,
                flags,
                signature,
                {
                    optional_string::__Cr_ctor_optional_string_ref_aba3b(t_4.p(), use_counter_name);
                    t_4.live()
                },
                body,
            );
            p_1
        }))
    }

    pub unsafe fn DeclareRuntimeFunction(name: *const string, signature: *const Signature) -> *mut RuntimeFunction {
        rt::ok!(CheckAlreadyDeclared_RuntimeFunction(name, c"runtime function".as_ptr()));
        Self::Declare_RuntimeFunction(
            name,
            RegisterDeclarable_RuntimeFunction(unique_ptr_RuntimeFunction::new_default_delete_RuntimeFunction_0({
                let p_1 = rt::operator_new(size_of::<RuntimeFunction>()) as *mut RuntimeFunction;
                RuntimeFunction::ctor(p_1, name, signature);
                p_1
            })),
        )
    }

    pub unsafe fn DeclareExternConstant(
        name: *mut Identifier,
        type_: *const Type,
        value: *mut string,
    ) -> *mut ExternConstant {
        rt::ok!(CheckAlreadyDeclared_Value(&raw const (*name).value, c"constant".as_ptr()));
        {
            rt::temp!(t_2, string);
            Self::Declare_ExternConstant(
                &raw const (*name).value,
                unique_ptr_ExternConstant::new_default_delete_ExternConstant_0({
                    let p_1 = rt::operator_new(size_of::<ExternConstant>()) as *mut ExternConstant;
                    ExternConstant::ctor(p_1, name, type_, {
                        string::__Cr_ctor_string_ref_366d5(t_2.p(), value);
                        t_2.live()
                    });
                    p_1
                }),
            )
        }
    }

    pub unsafe fn DeclareNamespaceConstant(
        name: *mut Identifier,
        type_: *const Type,
        body: *mut Expression,
    ) -> *mut NamespaceConstant {
        rt::ok!(CheckAlreadyDeclared_Value(&raw const (*name).value, c"constant".as_ptr()));
        let mut external_name = rt::room!(string);
        GlobalContext::MakeUniqueName(&raw mut external_name, &raw const (*name).value);
        let _external_name = rt::guard(&raw mut external_name);
        let mut namespaceConstant: unique_ptr_NamespaceConstant = {
            rt::temp!(t_2, string);
            unique_ptr_NamespaceConstant::new_393e({
                let p_1 = rt::operator_new(size_of::<NamespaceConstant>()) as *mut NamespaceConstant;
                NamespaceConstant::ctor(
                    p_1,
                    name,
                    {
                        string::__Cr_ctor_string_ref_c350e(t_2.p(), &raw mut external_name);
                        t_2.live()
                    },
                    type_,
                    body,
                );
                p_1
            })
        };
        let _namespaceConstant = rt::guard(&raw mut namespaceConstant);
        let result: *mut NamespaceConstant = namespaceConstant.get();
        Self::Declare_NamespaceConstant(
            &raw const (*name).value,
            unique_ptr_NamespaceConstant::new(&raw mut namespaceConstant),
        );
        result
    }

    pub unsafe fn DeclareGenericCallable(
        name: *const string,
        ast_node: *mut GenericCallableDeclaration,
    ) -> *mut GenericCallable {
        Self::Declare_GenericCallable(
            name,
            unique_ptr_GenericCallable::new_default_delete_GenericCallable_0({
                let p_1 = rt::operator_new(size_of::<GenericCallable>()) as *mut GenericCallable;
                GenericCallable::ctor(p_1, name, ast_node);
                p_1
            }),
        )
    }

    pub unsafe fn DeclareGenericType(name: *const string, ast_node: *mut GenericTypeDeclaration) -> *mut GenericType {
        Self::Declare_GenericType(
            name,
            unique_ptr_GenericType::new_default_delete_GenericType_0({
                let p_1 = rt::operator_new(size_of::<GenericType>()) as *mut GenericType;
                GenericType::ctor(p_1, name, ast_node);
                p_1
            }),
        )
    }

    pub unsafe fn GetGeneratedCallableName(
        ret: *mut string,
        name: *const string,
        specialized_types: *const vector_const_Type_ptr,
    ) {
        string::__Cr_ctor_string_ref_366d5(ret, name);
        let _result = rt::guard(ret);
        for type_ in rt::values(
            vector_const_Type_ptr::begin_const(specialized_types).__i_,
            vector_const_Type_ptr::end_const(specialized_types).__i_,
        ) {
            {
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
                string::op_add_assign_string_ref(ret, {
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"_".as_ptr(), {
                        rt::ok!(Type::SimpleName(t_2.p(), type_));
                        t_2.live()
                    });
                    t_1.live()
                })
            };
        }
        _result.forget();
    }

    pub unsafe fn DeclareOperator(name: *const string, m: *mut Macro) -> *mut Macro {
        Scope::AddDeclarable_Macro(GlobalContext::GetDefaultNamespace() as *mut Scope, name, m);
        m
    }
}

pub static kFromConstexprMacroName: rt::Const<*const i8> = rt::Const::new(c"FromConstexpr".as_ptr());

pub static kMacroEndLabelName: rt::Const<*const i8> = rt::Const::new(c"__macro_end".as_ptr());

pub static kBreakLabelName: rt::Const<*const i8> = rt::Const::new(c"__break".as_ptr());

pub static kContinueLabelName: rt::Const<*const i8> = rt::Const::new(c"__continue".as_ptr());

pub static kCatchLabelName: rt::Const<*const i8> = rt::Const::new(c"__catch".as_ptr());

pub static kNextCaseLabelName: rt::Const<*const i8> = rt::Const::new(c"__NextCase".as_ptr());

pub unsafe fn FilterDeclarables_Builtin(ret: *mut vector_Builtin_ptr, list: *mut vector_Declarable_ptr) {
    *ret = vector_Builtin_ptr::new();
    let _result = rt::guard(ret);
    for declarable in
        rt::values(vector_Declarable_ptr::begin_const(list).__i_, vector_Declarable_ptr::end_const(list).__i_)
    {
        let t = Builtin::DynamicCast(declarable);
        if !t.is_null() {
            vector_Builtin_ptr::push_back(ret, &raw const t);
        }
    }
    _result.forget();
}

pub unsafe fn FilterDeclarables_GenericCallable(
    ret: *mut vector_GenericCallable_ptr,
    list: *mut vector_Declarable_ptr,
) {
    *ret = vector_GenericCallable_ptr::new();
    let _result = rt::guard(ret);
    for declarable in
        rt::values(vector_Declarable_ptr::begin_const(list).__i_, vector_Declarable_ptr::end_const(list).__i_)
    {
        let t = GenericCallable::DynamicCast(declarable);
        if !t.is_null() {
            vector_GenericCallable_ptr::push_back(ret, &raw const t);
        }
    }
    _result.forget();
}

pub unsafe fn FilterDeclarables_GenericType(ret: *mut vector_GenericType_ptr, list: *mut vector_Declarable_ptr) {
    *ret = vector_GenericType_ptr::new();
    let _result = rt::guard(ret);
    for declarable in
        rt::values(vector_Declarable_ptr::begin_const(list).__i_, vector_Declarable_ptr::end_const(list).__i_)
    {
        let t = GenericType::DynamicCast(declarable);
        if !t.is_null() {
            vector_GenericType_ptr::push_back(ret, &raw const t);
        }
    }
    _result.forget();
}

pub unsafe fn FilterDeclarables_Macro(ret: *mut vector_Macro_ptr, list: *mut vector_Declarable_ptr) {
    *ret = vector_Macro_ptr::new();
    let _result = rt::guard(ret);
    for declarable in
        rt::values(vector_Declarable_ptr::begin_const(list).__i_, vector_Declarable_ptr::end_const(list).__i_)
    {
        let t = Macro::DynamicCast(declarable);
        if !t.is_null() {
            vector_Macro_ptr::push_back(ret, &raw const t);
        }
    }
    _result.forget();
}

pub unsafe fn FilterDeclarables_Namespace(ret: *mut vector_Namespace_ptr, list: *mut vector_Declarable_ptr) {
    *ret = vector_Namespace_ptr::new();
    let _result = rt::guard(ret);
    for declarable in
        rt::values(vector_Declarable_ptr::begin_const(list).__i_, vector_Declarable_ptr::end_const(list).__i_)
    {
        let t = Namespace::DynamicCast(declarable);
        if !t.is_null() {
            vector_Namespace_ptr::push_back(ret, &raw const t);
        }
    }
    _result.forget();
}

pub unsafe fn FilterDeclarables_RuntimeFunction(
    ret: *mut vector_RuntimeFunction_ptr,
    list: *mut vector_Declarable_ptr,
) {
    *ret = vector_RuntimeFunction_ptr::new();
    let _result = rt::guard(ret);
    for declarable in
        rt::values(vector_Declarable_ptr::begin_const(list).__i_, vector_Declarable_ptr::end_const(list).__i_)
    {
        let t = RuntimeFunction::DynamicCast(declarable);
        if !t.is_null() {
            vector_RuntimeFunction_ptr::push_back(ret, &raw const t);
        }
    }
    _result.forget();
}

pub unsafe fn FilterDeclarables_TypeAlias(ret: *mut vector_TypeAlias_ptr, list: *mut vector_Declarable_ptr) {
    *ret = vector_TypeAlias_ptr::new();
    let _result = rt::guard(ret);
    for declarable in
        rt::values(vector_Declarable_ptr::begin_const(list).__i_, vector_Declarable_ptr::end_const(list).__i_)
    {
        let t = TypeAlias::DynamicCast(declarable);
        if !t.is_null() {
            vector_TypeAlias_ptr::push_back(ret, &raw const t);
        }
    }
    _result.forget();
}

pub unsafe fn FilterDeclarables_Value(ret: *mut vector_Value_ptr, list: *mut vector_Declarable_ptr) {
    *ret = vector_Value_ptr::new();
    let _result = rt::guard(ret);
    for declarable in
        rt::values(vector_Declarable_ptr::begin_const(list).__i_, vector_Declarable_ptr::end_const(list).__i_)
    {
        let t = Value::DynamicCast(declarable);
        if !t.is_null() {
            vector_Value_ptr::push_back(ret, &raw const t);
        }
    }
    _result.forget();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Declarations {
    pub _empty: u8,
}

impl Declarations {
    #[inline]
    pub unsafe fn TryLookup(ret: *mut vector_Declarable_ptr, name: *const QualifiedName) {
        rt::ok!(Scope::Lookup(ret, *ContextualVariable_CurrentScope_Scope_ptr::Get(), name));
    }

    #[inline]
    pub unsafe fn TryLookupShallow(ret: *mut vector_Declarable_ptr, name: *const QualifiedName) {
        rt::ok!(Scope::LookupShallow(ret, *ContextualVariable_CurrentScope_Scope_ptr::Get(), name));
    }

    #[inline]
    pub unsafe fn TryLookup_Builtin(ret: *mut vector_Builtin_ptr, name: *const QualifiedName) {
        {
            rt::temp!(t_1, vector_Declarable_ptr);
            FilterDeclarables_Builtin(ret, {
                rt::ok!(Self::TryLookup(t_1.p(), name));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn TryLookup_GenericType(ret: *mut vector_GenericType_ptr, name: *const QualifiedName) {
        {
            rt::temp!(t_1, vector_Declarable_ptr);
            FilterDeclarables_GenericType(ret, {
                rt::ok!(Self::TryLookup(t_1.p(), name));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn TryLookup_Macro(ret: *mut vector_Macro_ptr, name: *const QualifiedName) {
        {
            rt::temp!(t_1, vector_Declarable_ptr);
            FilterDeclarables_Macro(ret, {
                rt::ok!(Self::TryLookup(t_1.p(), name));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn TryLookup_Value(ret: *mut vector_Value_ptr, name: *const QualifiedName) {
        {
            rt::temp!(t_1, vector_Declarable_ptr);
            FilterDeclarables_Value(ret, {
                rt::ok!(Self::TryLookup(t_1.p(), name));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn Lookup(ret: *mut vector_Declarable_ptr, name: *const QualifiedName) {
        rt::ok!(Self::TryLookup(ret, name));
        let _d = rt::guard(ret);
        if vector_Declarable_ptr::__Cr_empty_const_d5d17(ret) {
            {
                ReportError_i8_array_ref_5891(
                    c"cannot find \"".as_ptr() as *const [i8; 14],
                    name,
                    c"\"".as_ptr() as *const [i8; 2],
                );
                return rt::nothing();
            };
        }
        _d.forget();
    }

    #[inline]
    pub unsafe fn Declare_Builtin(name: *const string, d: *mut Builtin) -> *mut Builtin {
        Scope::AddDeclarable_Builtin(*ContextualVariable_CurrentScope_Scope_ptr::Get(), name, d);
        d
    }

    #[inline]
    pub unsafe fn Declare_Intrinsic(name: *const string, d: *mut Intrinsic) -> *mut Intrinsic {
        Scope::AddDeclarable_Intrinsic(*ContextualVariable_CurrentScope_Scope_ptr::Get(), name, d);
        d
    }

    #[inline]
    pub unsafe fn Declare_Macro(name: *const string, d: *mut Macro) -> *mut Macro {
        Scope::AddDeclarable_Macro(*ContextualVariable_CurrentScope_Scope_ptr::Get(), name, d);
        d
    }

    #[inline]
    pub unsafe fn Declare_RuntimeFunction(name: *const string, d: *mut RuntimeFunction) -> *mut RuntimeFunction {
        Scope::AddDeclarable_RuntimeFunction(*ContextualVariable_CurrentScope_Scope_ptr::Get(), name, d);
        d
    }

    #[inline]
    pub unsafe fn Declare_ExternConstant(name: *const string, mut d: unique_ptr_ExternConstant) -> *mut ExternConstant {
        let _d = rt::guard(&raw mut d);
        Scope::AddDeclarable_ExternConstant(
            *ContextualVariable_CurrentScope_Scope_ptr::Get(),
            name,
            RegisterDeclarable_ExternConstant(unique_ptr_ExternConstant::new(&raw mut d)),
        )
    }

    #[inline]
    pub unsafe fn Declare_GenericCallable(
        name: *const string,
        mut d: unique_ptr_GenericCallable,
    ) -> *mut GenericCallable {
        let _d = rt::guard(&raw mut d);
        Scope::AddDeclarable_GenericCallable(
            *ContextualVariable_CurrentScope_Scope_ptr::Get(),
            name,
            RegisterDeclarable_GenericCallable(unique_ptr_GenericCallable::new(&raw mut d)),
        )
    }

    #[inline]
    pub unsafe fn Declare_GenericType(name: *const string, mut d: unique_ptr_GenericType) -> *mut GenericType {
        let _d = rt::guard(&raw mut d);
        Scope::AddDeclarable_GenericType(
            *ContextualVariable_CurrentScope_Scope_ptr::Get(),
            name,
            RegisterDeclarable_GenericType(unique_ptr_GenericType::new(&raw mut d)),
        )
    }

    #[inline]
    pub unsafe fn Declare_Namespace(name: *const string, mut d: unique_ptr_Namespace) -> *mut Namespace {
        let _d = rt::guard(&raw mut d);
        Scope::AddDeclarable_Namespace(
            *ContextualVariable_CurrentScope_Scope_ptr::Get(),
            name,
            RegisterDeclarable_Namespace(unique_ptr_Namespace::new(&raw mut d)),
        )
    }

    #[inline]
    pub unsafe fn Declare_NamespaceConstant(
        name: *const string,
        mut d: unique_ptr_NamespaceConstant,
    ) -> *mut NamespaceConstant {
        let _d = rt::guard(&raw mut d);
        Scope::AddDeclarable_NamespaceConstant(
            *ContextualVariable_CurrentScope_Scope_ptr::Get(),
            name,
            RegisterDeclarable_NamespaceConstant(unique_ptr_NamespaceConstant::new(&raw mut d)),
        )
    }

    #[inline]
    pub unsafe fn Declare_TypeAlias(name: *const string, mut d: unique_ptr_TypeAlias) -> *mut TypeAlias {
        let _d = rt::guard(&raw mut d);
        Scope::AddDeclarable_TypeAlias(
            *ContextualVariable_CurrentScope_Scope_ptr::Get(),
            name,
            RegisterDeclarable_TypeAlias(unique_ptr_TypeAlias::new(&raw mut d)),
        )
    }
}
