// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/declarations.cc, src/torque/declarations.h

use crate::lib::memory::{allocator, default_delete, make_unique_with_args_3, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalStringBasicString, optional};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_copy, add_str, add_str_string, string};
use crate::lib::vector::{TypeVector, VectorDeclarable, vector};
use crate::src::base::contextual::ContextualVariable;
use crate::src::base::flags::Flags;
use crate::src::torque::ast::{
    Expression, GenericCallableDeclaration, GenericTypeDeclaration, Identifier, Statement, TypeDeclaration,
};
use crate::src::torque::copies::lib::vector::eq;
use crate::src::torque::declarable::{
    Builtin, BuiltinFlag, BuiltinKind, Callable, CurrentScope, Declarable, ExternConstant, ExternMacro,
    GenericCallable, GenericType, Intrinsic, Macro, Method, Namespace, NamespaceConstant, QualifiedName,
    RuntimeFunction, Scope, TorqueMacro, TypeAlias, Value, print_qualified_name,
};
use crate::src::torque::global_context::{GlobalContext, register_declarable};
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::types::{AggregateType, BuiltinPointerType, Signature, Type};
use crate::src::torque::utils::{ToStringWith3Args, report_error, report_error_3, report_error_4, report_error_i8_5};
use rt::offset_of;

pub static FROM_CONSTEXPR_MACRO_NAME: rt::Const<*const i8> = rt::Const::new(c"FromConstexpr".as_ptr());

pub static MACRO_END_LABEL_NAME: rt::Const<*const i8> = rt::Const::new(c"__macro_end".as_ptr());

pub static BREAK_LABEL_NAME: rt::Const<*const i8> = rt::Const::new(c"__break".as_ptr());

pub static CONTINUE_LABEL_NAME: rt::Const<*const i8> = rt::Const::new(c"__continue".as_ptr());

pub static CATCH_LABEL_NAME: rt::Const<*const i8> = rt::Const::new(c"__catch".as_ptr());

pub static NEXT_CASE_LABEL_NAME: rt::Const<*const i8> = rt::Const::new(c"__NextCase".as_ptr());

pub trait DynamicCast: Sized {
    unsafe fn dynamic_cast(declarable: *mut Declarable) -> *mut Self;
}

pub unsafe fn filter_declarables<T: Copy>(
    ret: *mut vector<*mut T, allocator<*mut T>>,
    list: *mut vector<*mut Declarable, allocator<*mut Declarable>>,
) where
    __split_buffer<*mut T>: rt::Destroy,
    vector<*mut T, allocator<*mut T>>: rt::Destroy,
    T: DynamicCast,
{
    *ret = vector::<*mut T, allocator<*mut T>>::new();
    let _result = rt::guard(ret);
    for declarable in rt::values(
        vector::<*mut Declarable, allocator<*mut Declarable>>::begin(list).__i,
        vector::<*mut Declarable, allocator<*mut Declarable>>::end(list).__i,
    ) {
        let t: *mut T = <T as DynamicCast>::dynamic_cast(declarable);
        if !t.is_null() {
            vector::<*mut T, allocator<*mut T>>::push_back_copy_5(ret, t);
        }
    }
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Declarations {
    pub _empty: u8,
}

impl Declarations {
    #[inline]
    pub unsafe fn try_lookup(
        ret: *mut vector<*mut Declarable, allocator<*mut Declarable>>,
        name: *const QualifiedName,
    ) {
        rt::ok!(Scope::lookup(ret, *ContextualVariable::<CurrentScope, *mut Scope>::get(), name));
    }

    #[inline]
    pub unsafe fn try_lookup_shallow(
        ret: *mut vector<*mut Declarable, allocator<*mut Declarable>>,
        name: *const QualifiedName,
    ) {
        rt::ok!(Scope::lookup_shallow(ret, *ContextualVariable::<CurrentScope, *mut Scope>::get(), name));
    }

    #[inline]
    pub unsafe fn try_lookup_as<T: Copy>(ret: *mut vector<*mut T, allocator<*mut T>>, name: *const QualifiedName)
    where
        __split_buffer<*mut T>: rt::Destroy,
        vector<*mut T, allocator<*mut T>>: rt::Destroy,
        T: DynamicCast,
    {
        {
            rt::temp!(t, vector<*mut Declarable, allocator<*mut Declarable>>);
            filter_declarables::<T>(ret, {
                rt::ok!(Self::try_lookup(t.p(), name));
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn declare<T: Copy>(name: *const string, d: *mut T) -> *mut T {
        Scope::add_declarable::<T>(*ContextualVariable::<CurrentScope, *mut Scope>::get(), name, d);
        d
    }

    #[inline]
    pub unsafe fn declare_unique_ptr<T: Copy>(name: *const string, mut d: unique_ptr<T, default_delete<T>>) -> *mut T
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
    {
        let _d = rt::guard(&raw mut d);
        Scope::add_declarable::<T>(
            *ContextualVariable::<CurrentScope, *mut Scope>::get(),
            name,
            register_declarable::<T>(unique_ptr::<T, default_delete<T>>::new_move(&raw mut d)),
        )
    }

    #[inline]
    pub unsafe fn lookup(ret: *mut vector<*mut Declarable, allocator<*mut Declarable>>, name: *const QualifiedName) {
        rt::ok!(Self::try_lookup(ret, name));
        let _d = rt::guard(ret);
        if vector::<*mut Declarable, allocator<*mut Declarable>>::empty(ret) {
            {
                report_error_i8_5::<14, *const QualifiedName, 2, *const QualifiedName>(
                    rt::literal(b"cannot find \"\0"),
                    name,
                    rt::literal(b"\"\0"),
                );
                return rt::nothing();
            };
        }
        core::mem::forget(_d);
    }
}

pub unsafe fn ensure_nonempty(
    ret: *mut vector<*mut GenericCallable, allocator<*mut GenericCallable>>,
    list: *mut vector<*mut GenericCallable, allocator<*mut GenericCallable>>,
    name: *const string,
    mut kind: *const i8,
) {
    if vector::<*mut GenericCallable, allocator<*mut GenericCallable>>::empty(list) {
        {
            report_error_4::<13, *mut *const i8, 8, *const string, *const string>(
                rt::literal(b"there is no \0"),
                &raw mut kind,
                rt::literal(b" named \0"),
                name,
            );
            return rt::nothing();
        };
    }
    *ret = vector::<*mut GenericCallable, allocator<*mut GenericCallable>>::new_move(list);
}

pub unsafe fn ensure_unique<T: Copy, Name: Copy>(
    list: *const vector<*mut T, allocator<*mut T>>,
    name: *const Name,
    mut kind: *const i8,
) -> *mut T
where
    *mut string: ToStringWith3Args<*const [i8; 13], *mut *const i8, *const [i8; 8], *const Name, *const [i8; 13], *const Name>
        + ToStringWith3Args<*const [i8; 24], *mut *const i8, *const [i8; 2], *const Name, *const [i8; 24], *const Name>,
{
    if vector::<*mut T, allocator<*mut T>>::empty(list) {
        {
            report_error_4::<13, *mut *const i8, 8, *const Name, *const Name>(
                rt::literal(b"there is no \0"),
                &raw mut kind,
                rt::literal(b" named \0"),
                name,
            );
            return rt::nothing();
        };
    }
    if vector::<*mut T, allocator<*mut T>>::size(list) >= 2 {
        {
            report_error_4::<24, *mut *const i8, 2, *const Name, *const Name>(
                rt::literal(b"ambiguous reference to \0"),
                &raw mut kind,
                rt::literal(b" \0"),
                name,
            );
            return rt::nothing();
        };
    }
    *vector::<*mut T, allocator<*mut T>>::front(list)
}

pub unsafe fn check_already_declared<T: Copy>(name: *const string, new_type: *const i8)
where
    __split_buffer<*mut T>: rt::Destroy,
    vector<*mut T, allocator<*mut T>>: rt::Destroy,
    T: DynamicCast,
{
    let mut declarations = rt::room::<vector<*mut T, allocator<*mut T>>>();
    {
        rt::temp!(t, string);
        rt::temp!(t_2, QualifiedName);
        rt::temp!(t_3, vector<*mut Declarable, allocator<*mut Declarable>>);
        filter_declarables::<T>(&raw mut declarations, {
            rt::ok!(Declarations::try_lookup_shallow(t_3.p(), {
                *t_2.p() = QualifiedName::new({
                    *t.p() = string::new_copy(name);
                    t.live()
                });
                t_2.live()
            }));
            t_3.live()
        });
    }
    let _declarations = rt::guard(&raw mut declarations);
    if !vector::<*mut T, allocator<*mut T>>::empty(&raw const declarations) {
        let mut scope = *ContextualVariable::<CurrentScope, *mut Scope>::get();
        {
            report_error_3::<
                *const [i8; 18],
                *const string,
                [i8; 8],
                i8,
                *mut *mut Scope,
                *const [i8; 2],
                *const [i8; 2],
            >(
                rt::literal(b"cannot redeclare \0"),
                name,
                rt::literal(b" (type \0"),
                new_type,
                &raw mut scope,
                rt::literal(b")\0"),
            );
            return rt::nothing();
        };
    }
}

impl Declarations {
    pub unsafe fn lookup_global_scope(
        ret: *mut vector<*mut Declarable, allocator<*mut Declarable>>,
        name: *const QualifiedName,
    ) {
        rt::ok!(Scope::lookup(ret, GlobalContext::get_default_namespace() as *mut Scope, name));
        let _d = rt::guard(ret);
        if vector::<*mut Declarable, allocator<*mut Declarable>>::empty(ret) {
            rt::local!(s, stringstream);
            stringstream::construct(s);
            let _s = rt::guard(s);
            print_str(
                print_qualified_name(
                    print_str(
                        (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c"cannot find \"".as_ptr(),
                    ),
                    name,
                ),
                c"\" in global scope".as_ptr(),
            );
            {
                rt::temp!(t, string);
                {
                    report_error::<*mut string, string>({
                        stringstream::str(t.p(), s);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        core::mem::forget(_d);
    }

    pub unsafe fn lookup_type_alias(name: *const QualifiedName) -> *const TypeAlias {
        let declaration: *mut TypeAlias = {
            rt::temp!(t, vector<*mut Declarable, allocator<*mut Declarable>>);
            rt::temp!(t_2, vector<*mut TypeAlias, allocator<*mut TypeAlias>>);
            rt::ok!(ensure_unique::<TypeAlias, QualifiedName>(
                {
                    filter_declarables::<TypeAlias>(t_2.p(), {
                        rt::ok!(Self::lookup(t.p(), name));
                        t.live()
                    });
                    t_2.live()
                },
                name,
                c"type".as_ptr()
            ))
        };
        declaration
    }

    pub unsafe fn lookup_type(name: *const QualifiedName) -> *const Type {
        TypeAlias::type_(Self::lookup_type_alias(name))
    }

    pub unsafe fn lookup_type_identifier(name: *const Identifier) -> *const Type {
        let alias: *const TypeAlias = rt::ok!(Self::lookup_type_alias(
            &rt::scoped(QualifiedName::new(&mut rt::scoped(string::new_copy(&raw const (*name).value)).0)).0
        ));
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::add_definition((*name).base.pos, TypeAlias::get_declaration_position(alias));
        }
        rt::ok!(TypeAlias::type_(alias))
    }

    pub unsafe fn try_lookup_type(name: *const QualifiedName) -> optional<*const Type> {
        let mut decls = rt::room!(vector<*mut TypeAlias, allocator<*mut TypeAlias>>);
        {
            rt::temp!(t, vector<*mut Declarable, allocator<*mut Declarable>>);
            filter_declarables::<TypeAlias>(&raw mut decls, {
                rt::ok!(Self::try_lookup(t.p(), name));
                t.live()
            });
        }
        let _decls = rt::guard(&raw mut decls);
        if vector::<*mut TypeAlias, allocator<*mut TypeAlias>>::empty(&raw const decls) {
            return optional::<*const Type>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_v(rt::ok!(TypeAlias::type_(rt::ok!(ensure_unique::<TypeAlias, QualifiedName>(
            &raw const decls,
            name,
            c"type".as_ptr()
        )))))
    }

    pub unsafe fn lookup_global_type(name: *const QualifiedName) -> *const Type {
        let declaration: *mut TypeAlias = {
            rt::temp!(t, vector<*mut Declarable, allocator<*mut Declarable>>);
            rt::temp!(t_2, vector<*mut TypeAlias, allocator<*mut TypeAlias>>);
            rt::ok!(ensure_unique::<TypeAlias, QualifiedName>(
                {
                    filter_declarables::<TypeAlias>(t_2.p(), {
                        rt::ok!(Self::lookup_global_scope(t.p(), name));
                        t.live()
                    });
                    t_2.live()
                },
                name,
                c"type".as_ptr()
            ))
        };
        rt::ok!(TypeAlias::type_(declaration))
    }

    pub unsafe fn find_some_internal_builtin_with_type(type_: *const BuiltinPointerType) -> *mut Builtin {
        let range: *const VectorDeclarable = GlobalContext::all_declarables();
        for declarable in rt::each(VectorDeclarable::begin(range).__i, VectorDeclarable::end(range).__i) {
            let builtin: *mut Builtin = Builtin::dynamic_cast((*declarable).get());
            if !builtin.is_null() {
                if !Callable::is_external(builtin as *const Callable)
                    && matches!(Builtin::kind(builtin), BuiltinKind::Stub)
                    && (*Callable::signature(builtin as *const Callable)).return_type
                        == BuiltinPointerType::return_type(type_)
                    && eq(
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

    pub unsafe fn lookup_value(name: *const QualifiedName) -> *mut Value {
        rt::temp!(t, vector<*mut Declarable, allocator<*mut Declarable>>);
        rt::temp!(t_2, vector<*mut Value, allocator<*mut Value>>);
        rt::ok!(ensure_unique::<Value, QualifiedName>(
            {
                filter_declarables::<Value>(t_2.p(), {
                    rt::ok!(Self::lookup(t.p(), name));
                    t.live()
                });
                t_2.live()
            },
            name,
            c"value".as_ptr()
        ))
    }

    pub unsafe fn try_lookup_macro(name: *const string, types: *const TypeVector) -> *mut Macro {
        let mut macros = rt::room!(vector<*mut Macro, allocator<*mut Macro>>);
        rt::ok!(Self::try_lookup_as::<Macro>(
            &raw mut macros,
            &rt::scoped(QualifiedName::new(&mut rt::scoped(string::new_copy(name)).0)).0
        ));
        let _macros = rt::guard(&raw mut macros);
        for m in rt::each(
            vector::<*mut Macro, allocator<*mut Macro>>::begin_mut(&raw mut macros).__i,
            vector::<*mut Macro, allocator<*mut Macro>>::end_mut(&raw mut macros).__i,
        ) {
            let mut signature_types = rt::room!(TypeVector);
            Signature::get_explicit_types(&raw mut signature_types, Callable::signature(*m as *const Callable));
            let _signature_types = rt::guard(&raw mut signature_types);
            if eq(&raw const signature_types, types)
                && !(*Callable::signature(*m as *const Callable)).parameter_types.var_args
            {
                return *m;
            }
        }
        std::ptr::null_mut::<Macro>()
    }

    pub unsafe fn try_lookup_builtin(name: *const QualifiedName) -> optional<*mut Builtin> {
        let mut builtins = rt::room!(vector<*mut Builtin, allocator<*mut Builtin>>);
        rt::ok!(Self::try_lookup_as::<Builtin>(&raw mut builtins, name));
        let _builtins = rt::guard(&raw mut builtins);
        if vector::<*mut Builtin, allocator<*mut Builtin>>::empty(&raw const builtins) {
            return optional::<*mut Builtin>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_v(rt::ok!(ensure_unique::<Builtin, string>(
            &raw const builtins,
            &raw const (*name).name,
            c"builtin".as_ptr()
        )))
    }

    pub unsafe fn lookup_generic(
        ret: *mut vector<*mut GenericCallable, allocator<*mut GenericCallable>>,
        name: *const string,
    ) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, QualifiedName);
            rt::temp!(t_2, vector<*mut Declarable, allocator<*mut Declarable>>);
            rt::temp!(t_4, vector<*mut GenericCallable, allocator<*mut GenericCallable>>);
            rt::ok!(ensure_nonempty(
                ret,
                {
                    filter_declarables::<GenericCallable>(t_4.p(), {
                        rt::ok!(Self::lookup(t_2.p(), {
                            *t_3.p() = QualifiedName::new({
                                *t.p() = string::new_copy(name);
                                t.live()
                            });
                            t_3.live()
                        }));
                        t_2.live()
                    });
                    t_4.live()
                },
                name,
                c"generic callable".as_ptr()
            ));
        }
    }

    pub unsafe fn lookup_unique_generic(name: *const QualifiedName) -> *mut GenericCallable {
        rt::temp!(t, vector<*mut Declarable, allocator<*mut Declarable>>);
        rt::temp!(t_2, vector<*mut GenericCallable, allocator<*mut GenericCallable>>);
        rt::ok!(ensure_unique::<GenericCallable, QualifiedName>(
            {
                filter_declarables::<GenericCallable>(t_2.p(), {
                    rt::ok!(Self::lookup(t.p(), name));
                    t.live()
                });
                t_2.live()
            },
            name,
            c"generic callable".as_ptr()
        ))
    }

    pub unsafe fn lookup_unique_generic_type(name: *const QualifiedName) -> *mut GenericType {
        rt::temp!(t, vector<*mut Declarable, allocator<*mut Declarable>>);
        rt::temp!(t_2, vector<*mut GenericType, allocator<*mut GenericType>>);
        rt::ok!(ensure_unique::<GenericType, QualifiedName>(
            {
                filter_declarables::<GenericType>(t_2.p(), {
                    rt::ok!(Self::lookup(t.p(), name));
                    t.live()
                });
                t_2.live()
            },
            name,
            c"generic type".as_ptr()
        ))
    }

    pub unsafe fn lookup_global_unique_generic_type(name: *const string) -> *mut GenericType {
        rt::temp!(t, string);
        rt::temp!(t_3, QualifiedName);
        rt::temp!(t_2, vector<*mut Declarable, allocator<*mut Declarable>>);
        rt::temp!(t_4, vector<*mut GenericType, allocator<*mut GenericType>>);
        rt::ok!(ensure_unique::<GenericType, string>(
            {
                filter_declarables::<GenericType>(t_4.p(), {
                    rt::ok!(Self::lookup_global_scope(t_2.p(), {
                        *t_3.p() = QualifiedName::new({
                            *t.p() = string::new_copy(name);
                            t.live()
                        });
                        t_3.live()
                    }));
                    t_2.live()
                });
                t_4.live()
            },
            name,
            c"generic type".as_ptr()
        ))
    }

    pub unsafe fn try_lookup_generic_type(name: *const QualifiedName) -> optional<*mut GenericType> {
        let mut results = rt::room!(vector<*mut GenericType, allocator<*mut GenericType>>);
        rt::ok!(Self::try_lookup_as::<GenericType>(&raw mut results, name));
        let _results = rt::guard(&raw mut results);
        if vector::<*mut GenericType, allocator<*mut GenericType>>::empty(&raw const results) {
            return optional::<*mut GenericType>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_v(rt::ok!(ensure_unique::<GenericType, string>(
            &raw const results,
            &raw const (*name).name,
            c"generic type".as_ptr()
        )))
    }

    pub unsafe fn declare_namespace(name: *const string) -> *mut Namespace {
        Self::declare_unique_ptr::<Namespace>(name, make_unique_with_args_3::<*const string, Namespace>(name))
    }

    pub unsafe fn declare_type(name: *const Identifier, type_: *const Type) -> *mut TypeAlias {
        rt::ok!(check_already_declared::<TypeAlias>(&raw const (*name).value, c"type".as_ptr()));
        Self::declare_unique_ptr::<TypeAlias>(
            &raw const (*name).value,
            unique_ptr::<TypeAlias, default_delete<TypeAlias>>::with_p({
                let p = rt::operator_new(size_of::<TypeAlias>()) as *mut TypeAlias;

                TypeAlias::construct(p, type_, true, (*name).base.pos);
                p
            }),
        )
    }

    pub unsafe fn predeclare_type_alias(
        name: *const Identifier,
        type_: *mut TypeDeclaration,
        redeclaration: bool,
    ) -> *mut TypeAlias {
        rt::ok!(check_already_declared::<TypeAlias>(&raw const (*name).value, c"type".as_ptr()));
        rt::scoped!(unique_ptr<TypeAlias, default_delete<TypeAlias>>, alias_ptr = unique_ptr::<TypeAlias, default_delete<TypeAlias>>::with_p({
            let p = rt::operator_new(size_of::<TypeAlias>()) as *mut TypeAlias;

            TypeAlias::construct_type_declaration(p, type_, redeclaration, (*name).base.pos);
            p
        }));
        Self::declare_unique_ptr::<TypeAlias>(
            &raw const (*name).value,
            unique_ptr::<TypeAlias, default_delete<TypeAlias>>::new_move(&raw mut alias_ptr),
        )
    }

    pub unsafe fn create_torque_macro(
        external_name: *mut string,
        readable_name: *mut string,
        exported_to_csa: bool,
        signature: *mut Signature,
        body: optional<*mut Statement>,
        is_user_defined: bool,
    ) -> *mut TorqueMacro {
        {
            rt::temp!(t, string);
            string::assign_move(external_name, {
                GlobalContext::make_unique_name(t.p(), external_name);
                t.live()
            });
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            register_declarable::<TorqueMacro>(unique_ptr::<TorqueMacro, default_delete<TorqueMacro>>::with_p({
                let p = rt::operator_new(size_of::<TorqueMacro>()) as *mut TorqueMacro;
                let _part = rt::on_throw(|| rt::operator_delete(p as *mut rt::c_void));
                rt::ok!(TorqueMacro::construct(
                    p,
                    {
                        *t.p() = string::new_move(external_name);
                        t.live()
                    },
                    {
                        *t_2.p() = string::new_move(readable_name);
                        t_2.live()
                    },
                    signature,
                    body,
                    is_user_defined,
                    exported_to_csa
                ));
                p
            }))
        }
    }

    pub unsafe fn create_extern_macro(
        name: *mut string,
        external_assembler_name: *mut string,
        signature: *mut Signature,
    ) -> *mut ExternMacro {
        rt::temp!(t, string);
        rt::temp!(t_2, Signature);
        register_declarable::<ExternMacro>(unique_ptr::<ExternMacro, default_delete<ExternMacro>>::with_p({
            let p = rt::operator_new(size_of::<ExternMacro>()) as *mut ExternMacro;
            let _part = rt::on_throw(|| rt::operator_delete(p as *mut rt::c_void));
            rt::ok!(ExternMacro::construct(
                p,
                name,
                {
                    *t.p() = string::new_move(external_assembler_name);
                    t.live()
                },
                {
                    Signature::construct_move(t_2.p(), signature);
                    t_2.live()
                }
            ));
            p
        }))
    }

    pub unsafe fn declare_macro(
        name: *const string,
        accessible_from_csa: bool,
        external_assembler_name: *mut OptionalStringBasicString,
        signature: *const Signature,
        body: optional<*mut Statement>,
        op: *mut OptionalStringBasicString,
        is_user_defined: bool,
    ) -> *mut Macro {
        let existing_macro: *mut Macro = {
            rt::temp!(t, TypeVector);
            rt::ok!(Self::try_lookup_macro(name, {
                Signature::get_explicit_types(t.p(), signature);
                t.live()
            }))
        };
        if !existing_macro.is_null() {
            if Declarable::parent_scope(existing_macro as *const Declarable)
                == *ContextualVariable::<CurrentScope, *mut Scope>::get()
            {
                {
                    report_error_i8_5::<24, *const string, 36, *const string>(
                        rt::literal(b"cannot redeclare macro \0"),
                        name,
                        rt::literal(b" with identical explicit parameters\0"),
                    );
                    return rt::nothing();
                };
            }
        }
        let macro_: *mut Macro = if OptionalStringBasicString::to_bool(external_assembler_name) {
            {
                rt::temp!(t, string);
                rt::temp!(t_3, string);
                rt::temp!(t_2, Signature);
                rt::ok!(Self::create_extern_macro(
                    {
                        *t.p() = string::new_copy(name);
                        t.live()
                    },
                    {
                        *t_3.p() = string::new_move(OptionalStringBasicString::deref_mut(external_assembler_name));
                        t_3.live()
                    },
                    {
                        Signature::construct_copy(t_2.p(), signature);
                        t_2.live()
                    }
                )) as *mut Macro
            }
        } else {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, Signature);
                rt::ok!(Self::create_torque_macro(
                    {
                        *t.p() = string::new_copy(name);
                        t.live()
                    },
                    {
                        *t_2.p() = string::new_copy(name);
                        t_2.live()
                    },
                    accessible_from_csa,
                    {
                        Signature::construct_copy(t_3.p(), signature);
                        t_3.live()
                    },
                    body,
                    is_user_defined
                )) as *mut Macro
            }
        };
        Self::declare::<Macro>(name, macro_);
        if OptionalStringBasicString::to_bool(op) {
            if {
                rt::temp!(t, TypeVector);
                !rt::ok!(Self::try_lookup_macro(OptionalStringBasicString::deref_mut(op), {
                    Signature::get_explicit_types(t.p(), signature);
                    t.live()
                }))
                .is_null()
            } {
                {
                    report_error_i8_5::<27, *const string, 36, *const string>(
                        rt::literal(b"cannot redeclare operator \0"),
                        name,
                        rt::literal(b" with identical explicit parameters\0"),
                    );
                    return rt::nothing();
                };
            }
            Self::declare_operator(OptionalStringBasicString::deref_mut(op), macro_);
        }
        macro_
    }

    pub unsafe fn create_method(
        container_type: *mut AggregateType,
        name: *const string,
        signature: *mut Signature,
        body: *mut Statement,
    ) -> *mut Method {
        let mut generated_name = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            GlobalContext::make_unique_name(&raw mut generated_name, {
                add_copy(
                    t_4.p(),
                    {
                        add_str_string(
                            t_2.p(),
                            {
                                add_str(t_3.p(), c"Method_".as_ptr(), {
                                    rt::ok!(Type::simple_name(t.p(), container_type as *const Type));
                                    t.live()
                                });
                                t_3.live()
                            },
                            c"_".as_ptr(),
                        );
                        t_2.live()
                    },
                    name,
                );
                t_4.live()
            });
        }
        let _generated_name = rt::guard(&raw mut generated_name);
        let result: *mut Method = {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            register_declarable::<Method>(unique_ptr::<Method, default_delete<Method>>::with_p({
                let p = rt::operator_new(size_of::<Method>()) as *mut Method;
                let _part = rt::on_throw(|| rt::operator_delete(p as *mut rt::c_void));
                rt::ok!(Method::construct(
                    p,
                    container_type,
                    {
                        *t.p() = string::new_copy(&raw const generated_name);
                        t.live()
                    },
                    {
                        *t_2.p() = string::new_copy(name);
                        t_2.live()
                    },
                    signature,
                    body
                ));
                p
            }))
        };
        AggregateType::register_method(container_type, result);
        result
    }

    pub unsafe fn create_intrinsic(name: *const string, signature: *const Signature) -> *mut Intrinsic {
        let result: *mut Intrinsic = {
            rt::temp!(t, string);
            register_declarable::<Intrinsic>(unique_ptr::<Intrinsic, default_delete<Intrinsic>>::with_p({
                let p = rt::operator_new(size_of::<Intrinsic>()) as *mut Intrinsic;
                let _part = rt::on_throw(|| rt::operator_delete(p as *mut rt::c_void));
                rt::ok!(Intrinsic::construct(
                    p,
                    {
                        *t.p() = string::new_copy(name);
                        t.live()
                    },
                    signature
                ));
                p
            }))
        };
        result
    }

    pub unsafe fn declare_intrinsic(name: *const string, signature: *const Signature) -> *mut Intrinsic {
        let result: *mut Intrinsic = rt::ok!(Self::create_intrinsic(name, signature));
        Self::declare::<Intrinsic>(name, result);
        result
    }

    pub unsafe fn create_builtin(
        external_name: *mut string,
        readable_name: *mut string,
        kind: BuiltinKind,
        flags: Flags<BuiltinFlag, i32>,
        signature: *mut Signature,
        use_counter_name: *mut OptionalStringBasicString,
        body: optional<*mut Statement>,
    ) -> *mut Builtin {
        rt::temp!(t, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, OptionalStringBasicString);
        register_declarable::<Builtin>(unique_ptr::<Builtin, default_delete<Builtin>>::with_p({
            let p = rt::operator_new(size_of::<Builtin>()) as *mut Builtin;

            Builtin::construct(
                p,
                {
                    *t.p() = string::new_move(external_name);
                    t.live()
                },
                {
                    *t_3.p() = string::new_move(readable_name);
                    t_3.live()
                },
                kind,
                flags,
                signature,
                {
                    OptionalStringBasicString::construct_move_optional_move(t_2.p(), use_counter_name);
                    t_2.live()
                },
                body,
            );
            p
        }))
    }

    pub unsafe fn declare_runtime_function(name: *const string, signature: *const Signature) -> *mut RuntimeFunction {
        rt::ok!(check_already_declared::<RuntimeFunction>(name, c"runtime function".as_ptr()));
        Self::declare::<RuntimeFunction>(
            name,
            register_declarable::<RuntimeFunction>(
                unique_ptr::<RuntimeFunction, default_delete<RuntimeFunction>>::with_p({
                    let p = rt::operator_new(size_of::<RuntimeFunction>()) as *mut RuntimeFunction;

                    RuntimeFunction::construct(p, name, signature);
                    p
                }),
            ),
        )
    }

    pub unsafe fn declare_extern_constant(
        name: *mut Identifier,
        type_: *const Type,
        value: *mut string,
    ) -> *mut ExternConstant {
        rt::ok!(check_already_declared::<Value>(&raw const (*name).value, c"constant".as_ptr()));
        {
            rt::temp!(t, string);
            Self::declare_unique_ptr::<ExternConstant>(
                &raw const (*name).value,
                unique_ptr::<ExternConstant, default_delete<ExternConstant>>::with_p({
                    let p = rt::operator_new(size_of::<ExternConstant>()) as *mut ExternConstant;

                    ExternConstant::construct(p, name, type_, {
                        *t.p() = string::new_copy(value);
                        t.live()
                    });
                    p
                }),
            )
        }
    }

    pub unsafe fn declare_namespace_constant(
        name: *mut Identifier,
        type_: *const Type,
        body: *mut Expression,
    ) -> *mut NamespaceConstant {
        rt::ok!(check_already_declared::<Value>(&raw const (*name).value, c"constant".as_ptr()));
        let mut external_name = rt::room!(string);
        GlobalContext::make_unique_name(&raw mut external_name, &raw const (*name).value);
        let _external_name = rt::guard(&raw mut external_name);
        rt::scoped!(unique_ptr<NamespaceConstant, default_delete<NamespaceConstant>>, namespace_constant = {
            rt::temp!(t, string);
            unique_ptr::<NamespaceConstant, default_delete<NamespaceConstant>>::with_p({
                let p = rt::operator_new(size_of::<NamespaceConstant>()) as *mut NamespaceConstant;

                NamespaceConstant::construct(p, name, {
                    *t.p() = string::new_move(&raw mut external_name);
                    t.live()
                }, type_, body);
                p
            })
        });
        let result: *mut NamespaceConstant = namespace_constant.get();
        Self::declare_unique_ptr::<NamespaceConstant>(
            &raw const (*name).value,
            unique_ptr::<NamespaceConstant, default_delete<NamespaceConstant>>::new_move(&raw mut namespace_constant),
        );
        result
    }

    pub unsafe fn declare_generic_callable(
        name: *const string,
        ast_node: *mut GenericCallableDeclaration,
    ) -> *mut GenericCallable {
        Self::declare_unique_ptr::<GenericCallable>(
            name,
            unique_ptr::<GenericCallable, default_delete<GenericCallable>>::with_p({
                let p = rt::operator_new(size_of::<GenericCallable>()) as *mut GenericCallable;

                GenericCallable::construct(p, name, ast_node);
                p
            }),
        )
    }

    pub unsafe fn declare_generic_type(name: *const string, ast_node: *mut GenericTypeDeclaration) -> *mut GenericType {
        Self::declare_unique_ptr::<GenericType>(
            name,
            unique_ptr::<GenericType, default_delete<GenericType>>::with_p({
                let p = rt::operator_new(size_of::<GenericType>()) as *mut GenericType;

                GenericType::construct(p, name, ast_node);
                p
            }),
        )
    }

    pub unsafe fn get_generated_callable_name(
        ret: *mut string,
        name: *const string,
        specialized_types: *const TypeVector,
    ) {
        *ret = string::new_copy(name);
        let _result = rt::guard(ret);
        for type_ in rt::values(TypeVector::begin(specialized_types).__i, TypeVector::end(specialized_types).__i) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                string::add_assign(ret, {
                    add_str(t_2.p(), c"_".as_ptr(), {
                        rt::ok!(Type::simple_name(t.p(), type_));
                        t.live()
                    });
                    t_2.live()
                });
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn declare_operator(name: *const string, m: *mut Macro) -> *mut Macro {
        Scope::add_declarable::<Macro>(GlobalContext::get_default_namespace() as *mut Scope, name, m);
        m
    }
}
