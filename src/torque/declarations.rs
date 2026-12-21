// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/declarations.cc, src/torque/declarations.h

use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalStringBasicString, optional_2};
use crate::lib::ostream::print_str;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_str, add_string, add_string_string_copy, string};
use crate::lib::vector::{TypeVector, VectorDeclarable, vector};
use crate::src::base::contextual::ContextualVariable;
use crate::src::base::flags::Flags;
use crate::src::torque::ast::{
    Expression, GenericCallableDeclaration, GenericTypeDeclaration, Identifier, Statement, TypeDeclaration,
};
use crate::src::torque::copies::lib::memory::make_unique_namespace_string;
use crate::src::torque::copies::lib::vector::eq;
use crate::src::torque::declarable::{
    Builtin, BuiltinFlag, BuiltinKind, CurrentScope, Declarable, ExternConstant, ExternMacro, GenericCallable,
    GenericType, Intrinsic, Macro, Method, Namespace, NamespaceConstant, QualifiedName, RuntimeFunction, Scope,
    TorqueMacro, TypeAlias, Value, print_qualified_name,
};
use crate::src::torque::global_context::{GlobalContext, register_declarable};
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::types::{AggregateType, BuiltinPointerType, Signature, Type};
use crate::src::torque::utils::{
    ToStringWith3Args, report_error, report_error_3, report_error_with_6_args, report_error_with_arg,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub static FROM_CONSTEXPR_MACRO_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"FromConstexpr".as_ptr()));

pub static MACRO_END_LABEL_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"__macro_end".as_ptr()));

pub static BREAK_LABEL_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"__break".as_ptr()));

pub static CONTINUE_LABEL_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"__continue".as_ptr()));

pub static CATCH_LABEL_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"__catch".as_ptr()));

pub static NEXT_CASE_LABEL_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"__NextCase".as_ptr()));

pub trait DynamicCast: Sized {
    unsafe fn dynamic_cast(declarable: Ptr<Declarable>) -> Ptr<Self>;
}

pub unsafe fn filter_declarables<T: Copy>(
    ret: Ptr<vector<Ptr<T>, allocator<Ptr<T>>>>,
    list: Ptr<vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>>,
) where
    __split_buffer<Ptr<T>>: rt::Destroy,
    vector<Ptr<T>, allocator<Ptr<T>>>: rt::Destroy,
    T: DynamicCast,
{
    *ret.m() = vector::new();
    let _result = rt::guard(ret);
    for declarable in rt::values(list.begin().__i, list.end().__i) {
        let t: Ptr<T> = <T as DynamicCast>::dynamic_cast(declarable);
        if !t.is_null() {
            ret.push_back_copy_4(t);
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
    pub unsafe fn try_lookup(ret: Ptr<vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>>, name: Ptr<QualifiedName>) {
        rt::ok!((*ContextualVariable::<CurrentScope, Ptr<Scope>>::get()).lookup(ret, name));
    }

    #[inline]
    pub unsafe fn try_lookup_shallow(
        ret: Ptr<vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>>,
        name: Ptr<QualifiedName>,
    ) {
        rt::ok!((*ContextualVariable::<CurrentScope, Ptr<Scope>>::get()).lookup_shallow(ret, name));
    }

    #[inline]
    pub unsafe fn try_lookup_as<T: Copy>(ret: Ptr<vector<Ptr<T>, allocator<Ptr<T>>>>, name: Ptr<QualifiedName>)
    where
        __split_buffer<Ptr<T>>: rt::Destroy,
        vector<Ptr<T>, allocator<Ptr<T>>>: rt::Destroy,
        T: DynamicCast,
    {
        {
            rt::temp!(t, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>);
            filter_declarables(ret, {
                rt::ok!(Self::try_lookup(t.p(), name));
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn declare<T: Copy>(name: Ptr<string>, d: Ptr<T>) -> Ptr<T> {
        (*ContextualVariable::<CurrentScope, Ptr<Scope>>::get()).add_declarable(name, d);
        d
    }

    #[inline]
    pub unsafe fn declare_unique_ptr<T: Copy>(name: Ptr<string>, mut d: unique_ptr<T, default_delete<T>>) -> Ptr<T>
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
    {
        let _d = rt::guard(d.p());
        (*ContextualVariable::<CurrentScope, Ptr<Scope>>::get())
            .add_declarable::<T>(name, register_declarable::<T>(unique_ptr::new_move(d.p())))
    }

    #[inline]
    pub unsafe fn lookup(ret: Ptr<vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>>, name: Ptr<QualifiedName>) {
        rt::ok!(Self::try_lookup(ret, name));
        let _d = rt::guard(ret);
        if ret.empty() {
            {
                report_error::<Ptr<QualifiedName>, 14, _, 2>(
                    Ptr::new(rt::literal(b"cannot find \"\0")),
                    name,
                    Ptr::new(rt::literal(b"\"\0")),
                );
                return rt::nothing();
            };
        }
        core::mem::forget(_d);
    }
}

pub unsafe fn ensure_nonempty(
    ret: Ptr<vector<Ptr<GenericCallable>, allocator<Ptr<GenericCallable>>>>,
    list: Ptr<vector<Ptr<GenericCallable>, allocator<Ptr<GenericCallable>>>>,
    name: Ptr<string>,
    mut kind: Ptr<i8>,
) {
    if list.empty() {
        {
            report_error_3::<Ptr<string>, 13, _, 8, _>(
                Ptr::new(rt::literal(b"there is no \0")),
                kind.p(),
                Ptr::new(rt::literal(b" named \0")),
                name,
            );
            return rt::nothing();
        };
    }
    *ret.m() = vector::new_move(list);
}

pub unsafe fn ensure_unique<Name: Copy, T: Copy>(
    list: Ptr<vector<Ptr<T>, allocator<Ptr<T>>>>,
    name: Ptr<Name>,
    mut kind: Ptr<i8>,
) -> Ptr<T>
where
    Ptr<string>: ToStringWith3Args<[i8; 13], Ptr<i8>, [i8; 8], Name, Ptr<[i8; 13]>, Ptr<Ptr<i8>>, Ptr<[i8; 8]>, Ptr<Name>>
        + ToStringWith3Args<[i8; 24], Ptr<i8>, [i8; 2], Name, Ptr<[i8; 24]>, Ptr<Ptr<i8>>, Ptr<[i8; 2]>, Ptr<Name>>,
{
    if list.empty() {
        {
            report_error_3::<Ptr<Name>, 13, _, 8, _>(
                Ptr::new(rt::literal(b"there is no \0")),
                kind.p(),
                Ptr::new(rt::literal(b" named \0")),
                name,
            );
            return rt::nothing();
        };
    }
    if list.size() >= 2 {
        {
            report_error_3::<Ptr<Name>, 24, _, 2, _>(
                Ptr::new(rt::literal(b"ambiguous reference to \0")),
                kind.p(),
                Ptr::new(rt::literal(b" \0")),
                name,
            );
            return rt::nothing();
        };
    }
    *list.front()
}

pub unsafe fn check_already_declared<T: Copy>(name: Ptr<string>, new_type: Ptr<i8>)
where
    __split_buffer<Ptr<T>>: rt::Destroy,
    vector<Ptr<T>, allocator<Ptr<T>>>: rt::Destroy,
    T: DynamicCast,
{
    let mut declarations = rt::room::<vector<Ptr<T>, allocator<Ptr<T>>>>();
    {
        rt::temp!(t, string);
        rt::temp!(t_2, QualifiedName);
        rt::temp!(t_3, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>);
        filter_declarables(declarations.p(), {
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
    let _declarations = rt::guard(declarations.p());
    if !declarations.empty() {
        let mut scope = *ContextualVariable::<CurrentScope, Ptr<Scope>>::get();
        {
            report_error_with_6_args::<Ptr<[i8; 2]>, [i8; 18], _, [i8; 8], _, _, [i8; 2]>(
                Ptr::new(rt::literal(b"cannot redeclare \0")),
                name,
                Ptr::new(rt::literal(b" (type \0")),
                new_type,
                scope.p(),
                Ptr::new(rt::literal(b")\0")),
            );
            return rt::nothing();
        };
    }
}

impl Declarations {
    pub unsafe fn lookup_global_scope(
        ret: Ptr<vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>>,
        name: Ptr<QualifiedName>,
    ) {
        rt::ok!(GlobalContext::get_default_namespace().lookup(ret, name));
        let _d = rt::guard(ret);
        if ret.empty() {
            rt::local!(s, stringstream);
            s.construct();
            let _s = rt::guard(s);
            print_str(
                print_qualified_name(
                    print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"cannot find \"".p()),
                    name,
                ),
                c"\" in global scope".p(),
            );
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        s.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        core::mem::forget(_d);
    }

    pub unsafe fn lookup_type_alias(name: Ptr<QualifiedName>) -> Ptr<TypeAlias> {
        let declaration: Ptr<TypeAlias> = {
            rt::temp!(t, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>);
            rt::temp!(t_2, vector<Ptr<TypeAlias>, allocator<Ptr<TypeAlias>>>);
            rt::ok!(ensure_unique::<_, TypeAlias>(
                {
                    filter_declarables::<TypeAlias>(t_2.p(), {
                        rt::ok!(Self::lookup(t.p(), name));
                        t.live()
                    });
                    t_2.live()
                },
                name,
                c"type".p()
            ))
        };
        declaration
    }

    pub unsafe fn lookup_type(name: Ptr<QualifiedName>) -> Ptr<Type> { Self::lookup_type_alias(name).type_() }

    pub unsafe fn lookup_type_identifier(name: Ptr<Identifier>) -> Ptr<Type> {
        let alias: Ptr<TypeAlias> = rt::ok!(Self::lookup_type_alias(Ptr::to(
            &mut rt::scoped(QualifiedName::new(Ptr::to(&mut rt::scoped(string::new_copy(name.value.p())).0))).0
        )));
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::add_definition(name.pos, alias.get_declaration_position());
        }
        rt::ok!(alias.type_())
    }

    pub unsafe fn try_lookup_type(name: Ptr<QualifiedName>) -> optional_2<Ptr<Type>> {
        let mut decls = rt::room!(vector<Ptr<TypeAlias>, allocator<Ptr<TypeAlias>>>);
        {
            rt::temp!(t, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>);
            filter_declarables(decls.p(), {
                rt::ok!(Self::try_lookup(t.p(), name));
                t.live()
            });
        }
        let _decls = rt::guard(decls.p());
        if decls.empty() {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        optional_2::from_value(rt::ok!(rt::ok!(ensure_unique(decls.p(), name, c"type".p())).type_()))
    }

    pub unsafe fn lookup_global_type(name: Ptr<QualifiedName>) -> Ptr<Type> {
        let declaration: Ptr<TypeAlias> = {
            rt::temp!(t, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>);
            rt::temp!(t_2, vector<Ptr<TypeAlias>, allocator<Ptr<TypeAlias>>>);
            rt::ok!(ensure_unique::<_, TypeAlias>(
                {
                    filter_declarables::<TypeAlias>(t_2.p(), {
                        rt::ok!(Self::lookup_global_scope(t.p(), name));
                        t.live()
                    });
                    t_2.live()
                },
                name,
                c"type".p()
            ))
        };
        rt::ok!(declaration.type_())
    }

    pub unsafe fn find_some_internal_builtin_with_type(type_: Ptr<BuiltinPointerType>) -> Ptr<Builtin> {
        let range: Ptr<VectorDeclarable> = GlobalContext::all_declarables();
        for declarable in rt::each(range.begin().__i, range.end().__i) {
            let builtin: Ptr<Builtin> = Builtin::dynamic_cast(declarable.get());
            if !builtin.is_null() {
                if !builtin.is_external()
                    && matches!(builtin.kind(), BuiltinKind::Stub)
                    && builtin.signature().return_type == type_.return_type()
                    && eq(builtin.signature().parameter_types.types.p(), type_.parameter_types())
                {
                    return builtin;
                }
            }
        }
        Ptr::null()
    }

    pub unsafe fn lookup_value(name: Ptr<QualifiedName>) -> Ptr<Value> {
        rt::temp!(t, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>);
        rt::temp!(t_2, vector<Ptr<Value>, allocator<Ptr<Value>>>);
        rt::ok!(ensure_unique::<_, Value>(
            {
                filter_declarables::<Value>(t_2.p(), {
                    rt::ok!(Self::lookup(t.p(), name));
                    t.live()
                });
                t_2.live()
            },
            name,
            c"value".p()
        ))
    }

    pub unsafe fn try_lookup_macro(name: Ptr<string>, types: Ptr<TypeVector>) -> Ptr<Macro> {
        let mut macros = rt::room!(vector<Ptr<Macro>, allocator<Ptr<Macro>>>);
        rt::ok!(Self::try_lookup_as(
            macros.p(),
            Ptr::to(&mut rt::scoped(QualifiedName::new(Ptr::to(&mut rt::scoped(string::new_copy(name)).0))).0)
        ));
        let _macros = rt::guard(macros.p());
        for m in rt::each(macros.begin_mut().__i, macros.end_mut().__i) {
            let mut signature_types = rt::room!(TypeVector);
            (*m).signature().get_explicit_types(signature_types.p());
            let _signature_types = rt::guard(signature_types.p());
            if eq(signature_types.p(), types) && !(*m).signature().parameter_types.var_args {
                return *m;
            }
        }
        Ptr::null()
    }

    pub unsafe fn try_lookup_builtin(name: Ptr<QualifiedName>) -> optional_2<Ptr<Builtin>> {
        let mut builtins = rt::room!(vector<Ptr<Builtin>, allocator<Ptr<Builtin>>>);
        rt::ok!(Self::try_lookup_as(builtins.p(), name));
        let _builtins = rt::guard(builtins.p());
        if builtins.empty() {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        optional_2::from_value(rt::ok!(ensure_unique(builtins.p(), name.name.p(), c"builtin".p())))
    }

    pub unsafe fn lookup_generic(
        ret: Ptr<vector<Ptr<GenericCallable>, allocator<Ptr<GenericCallable>>>>,
        name: Ptr<string>,
    ) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, QualifiedName);
            rt::temp!(t_2, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>);
            rt::temp!(t_4, vector<Ptr<GenericCallable>, allocator<Ptr<GenericCallable>>>);
            rt::ok!(ensure_nonempty(
                ret,
                {
                    filter_declarables::<GenericCallable>(t_4.p(), {
                        rt::ok!(Self::lookup(t_2.p(), {
                            *t_3.p().m() = QualifiedName::new({
                                *t.p().m() = string::new_copy(name);
                                t.live()
                            });
                            t_3.live()
                        }));
                        t_2.live()
                    });
                    t_4.live()
                },
                name,
                c"generic callable".p()
            ));
        }
    }

    pub unsafe fn lookup_unique_generic(name: Ptr<QualifiedName>) -> Ptr<GenericCallable> {
        rt::temp!(t, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>);
        rt::temp!(t_2, vector<Ptr<GenericCallable>, allocator<Ptr<GenericCallable>>>);
        rt::ok!(ensure_unique::<_, GenericCallable>(
            {
                filter_declarables::<GenericCallable>(t_2.p(), {
                    rt::ok!(Self::lookup(t.p(), name));
                    t.live()
                });
                t_2.live()
            },
            name,
            c"generic callable".p()
        ))
    }

    pub unsafe fn lookup_unique_generic_type(name: Ptr<QualifiedName>) -> Ptr<GenericType> {
        rt::temp!(t, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>);
        rt::temp!(t_2, vector<Ptr<GenericType>, allocator<Ptr<GenericType>>>);
        rt::ok!(ensure_unique::<_, GenericType>(
            {
                filter_declarables::<GenericType>(t_2.p(), {
                    rt::ok!(Self::lookup(t.p(), name));
                    t.live()
                });
                t_2.live()
            },
            name,
            c"generic type".p()
        ))
    }

    pub unsafe fn lookup_global_unique_generic_type(name: Ptr<string>) -> Ptr<GenericType> {
        rt::temp!(t, string);
        rt::temp!(t_3, QualifiedName);
        rt::temp!(t_2, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>);
        rt::temp!(t_4, vector<Ptr<GenericType>, allocator<Ptr<GenericType>>>);
        rt::ok!(ensure_unique::<_, GenericType>(
            {
                filter_declarables::<GenericType>(t_4.p(), {
                    rt::ok!(Self::lookup_global_scope(t_2.p(), {
                        *t_3.p().m() = QualifiedName::new({
                            *t.p().m() = string::new_copy(name);
                            t.live()
                        });
                        t_3.live()
                    }));
                    t_2.live()
                });
                t_4.live()
            },
            name,
            c"generic type".p()
        ))
    }

    pub unsafe fn try_lookup_generic_type(name: Ptr<QualifiedName>) -> optional_2<Ptr<GenericType>> {
        let mut results = rt::room!(vector<Ptr<GenericType>, allocator<Ptr<GenericType>>>);
        rt::ok!(Self::try_lookup_as(results.p(), name));
        let _results = rt::guard(results.p());
        if results.empty() {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        optional_2::from_value(rt::ok!(ensure_unique(results.p(), name.name.p(), c"generic type".p())))
    }

    pub unsafe fn declare_namespace(name: Ptr<string>) -> Ptr<Namespace> {
        Self::declare_unique_ptr::<Namespace>(name, make_unique_namespace_string(name))
    }

    pub unsafe fn declare_type(name: Ptr<Identifier>, type_: Ptr<Type>) -> Ptr<TypeAlias> {
        rt::ok!(check_already_declared::<TypeAlias>(name.value.p(), c"type".p()));
        Self::declare_unique_ptr::<TypeAlias>(
            name.value.p(),
            unique_ptr::<TypeAlias, default_delete<TypeAlias>>::with_ptr({
                let p = rt::operator_new(size_of::<TypeAlias>()).cast::<TypeAlias>();

                p.construct(type_, true, name.pos);
                p
            }),
        )
    }

    pub unsafe fn predeclare_type_alias(
        name: Ptr<Identifier>,
        type_: Ptr<TypeDeclaration>,
        redeclaration: bool,
    ) -> Ptr<TypeAlias> {
        rt::ok!(check_already_declared::<TypeAlias>(name.value.p(), c"type".p()));
        rt::scoped!(unique_ptr<TypeAlias, default_delete<TypeAlias>>, alias_ptr = unique_ptr::<TypeAlias, default_delete<TypeAlias>>::with_ptr({
            let p = rt::operator_new(size_of::<TypeAlias>()).cast::<TypeAlias>();

            p.construct_type_declaration(type_, redeclaration, name.pos);
            p
        }));
        Self::declare_unique_ptr::<TypeAlias>(name.value.p(), unique_ptr::new_move(alias_ptr.p()))
    }

    pub unsafe fn create_torque_macro(
        external_name: Ptr<string>,
        readable_name: Ptr<string>,
        exported_to_csa: bool,
        signature: Ptr<Signature>,
        body: optional_2<Ptr<Statement>>,
        is_user_defined: bool,
    ) -> Ptr<TorqueMacro> {
        {
            rt::temp!(t, string);
            external_name.assign_move({
                GlobalContext::make_unique_name(t.p(), external_name);
                t.live()
            });
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            register_declarable::<TorqueMacro>(unique_ptr::<TorqueMacro, default_delete<TorqueMacro>>::with_ptr({
                let p = rt::operator_new(size_of::<TorqueMacro>()).cast::<TorqueMacro>();
                let _part = rt::on_throw(|| rt::operator_delete(p.cast::<rt::c_void>()));
                rt::ok!(p.construct(
                    {
                        *t.p().m() = string::new_move(external_name);
                        t.live()
                    },
                    {
                        *t_2.p().m() = string::new_move(readable_name);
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
        name: Ptr<string>,
        external_assembler_name: Ptr<string>,
        signature: Ptr<Signature>,
    ) -> Ptr<ExternMacro> {
        rt::temp!(t, string);
        rt::temp!(t_2, Signature);
        register_declarable::<ExternMacro>(unique_ptr::<ExternMacro, default_delete<ExternMacro>>::with_ptr({
            let p = rt::operator_new(size_of::<ExternMacro>()).cast::<ExternMacro>();
            let _part = rt::on_throw(|| rt::operator_delete(p.cast::<rt::c_void>()));
            rt::ok!(p.construct(
                name,
                {
                    *t.p().m() = string::new_move(external_assembler_name);
                    t.live()
                },
                {
                    t_2.p().construct_move(signature);
                    t_2.live()
                }
            ));
            p
        }))
    }

    pub unsafe fn declare_macro(
        name: Ptr<string>,
        accessible_from_csa: bool,
        external_assembler_name: Ptr<OptionalStringBasicString>,
        signature: Ptr<Signature>,
        body: optional_2<Ptr<Statement>>,
        op: Ptr<OptionalStringBasicString>,
        is_user_defined: bool,
    ) -> Ptr<Macro> {
        let existing_macro: Ptr<Macro> = {
            rt::temp!(t, TypeVector);
            rt::ok!(Self::try_lookup_macro(name, {
                signature.get_explicit_types(t.p());
                t.live()
            }))
        };
        if !existing_macro.is_null() {
            if existing_macro.parent_scope() == *ContextualVariable::<CurrentScope, Ptr<Scope>>::get() {
                {
                    report_error::<Ptr<string>, 24, _, 36>(
                        Ptr::new(rt::literal(b"cannot redeclare macro \0")),
                        name,
                        Ptr::new(rt::literal(b" with identical explicit parameters\0")),
                    );
                    return rt::nothing();
                };
            }
        }
        let macro_: Ptr<Macro> = if external_assembler_name.to_bool() {
            {
                rt::temp!(t, string);
                rt::temp!(t_3, string);
                rt::temp!(t_2, Signature);
                rt::ok!(Self::create_extern_macro(
                    {
                        *t.p().m() = string::new_copy(name);
                        t.live()
                    },
                    {
                        *t_3.p().m() = string::new_move((*external_assembler_name).deref_mut());
                        t_3.live()
                    },
                    {
                        t_2.p().construct_copy(signature);
                        t_2.live()
                    }
                ))
                .cast()
            }
        } else {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, Signature);
                rt::ok!(Self::create_torque_macro(
                    {
                        *t.p().m() = string::new_copy(name);
                        t.live()
                    },
                    {
                        *t_2.p().m() = string::new_copy(name);
                        t_2.live()
                    },
                    accessible_from_csa,
                    {
                        t_3.p().construct_copy(signature);
                        t_3.live()
                    },
                    body,
                    is_user_defined
                ))
                .cast()
            }
        };
        Self::declare(name, macro_);
        if op.to_bool() {
            if {
                rt::temp!(t, TypeVector);
                !rt::ok!(Self::try_lookup_macro((*op).deref_mut(), {
                    signature.get_explicit_types(t.p());
                    t.live()
                }))
                .is_null()
            } {
                {
                    report_error::<Ptr<string>, 27, _, 36>(
                        Ptr::new(rt::literal(b"cannot redeclare operator \0")),
                        name,
                        Ptr::new(rt::literal(b" with identical explicit parameters\0")),
                    );
                    return rt::nothing();
                };
            }
            Self::declare_operator((*op).deref_mut(), macro_);
        }
        macro_
    }

    pub unsafe fn create_method(
        container_type: Ptr<AggregateType>,
        name: Ptr<string>,
        signature: Ptr<Signature>,
        body: Ptr<Statement>,
    ) -> Ptr<Method> {
        let mut generated_name = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            GlobalContext::make_unique_name(generated_name.p(), {
                add_string_string_copy(
                    t_4.p(),
                    {
                        add_string(
                            t_2.p(),
                            {
                                add_str(t_3.p(), c"Method_".p(), {
                                    rt::ok!(container_type.simple_name(t.p()));
                                    t.live()
                                });
                                t_3.live()
                            },
                            c"_".p(),
                        );
                        t_2.live()
                    },
                    name,
                );
                t_4.live()
            });
        }
        let _generated_name = rt::guard(generated_name.p());
        let result: Ptr<Method> = {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            register_declarable::<Method>(unique_ptr::<Method, default_delete<Method>>::with_ptr({
                let p = rt::operator_new(size_of::<Method>()).cast::<Method>();
                let _part = rt::on_throw(|| rt::operator_delete(p.cast::<rt::c_void>()));
                rt::ok!(p.construct(
                    container_type,
                    {
                        *t.p().m() = string::new_copy(generated_name.p());
                        t.live()
                    },
                    {
                        *t_2.p().m() = string::new_copy(name);
                        t_2.live()
                    },
                    signature,
                    body
                ));
                p
            }))
        };
        container_type.register_method(result);
        result
    }

    pub unsafe fn create_intrinsic(name: Ptr<string>, signature: Ptr<Signature>) -> Ptr<Intrinsic> {
        let result: Ptr<Intrinsic> = {
            rt::temp!(t, string);
            register_declarable::<Intrinsic>(unique_ptr::<Intrinsic, default_delete<Intrinsic>>::with_ptr({
                let p = rt::operator_new(size_of::<Intrinsic>()).cast::<Intrinsic>();
                let _part = rt::on_throw(|| rt::operator_delete(p.cast::<rt::c_void>()));
                rt::ok!(p.construct(
                    {
                        *t.p().m() = string::new_copy(name);
                        t.live()
                    },
                    signature
                ));
                p
            }))
        };
        result
    }

    pub unsafe fn declare_intrinsic(name: Ptr<string>, signature: Ptr<Signature>) -> Ptr<Intrinsic> {
        let result: Ptr<Intrinsic> = rt::ok!(Self::create_intrinsic(name, signature));
        Self::declare(name, result);
        result
    }

    pub unsafe fn create_builtin(
        external_name: Ptr<string>,
        readable_name: Ptr<string>,
        kind: BuiltinKind,
        flags: Flags<BuiltinFlag, i32>,
        signature: Ptr<Signature>,
        use_counter_name: Ptr<OptionalStringBasicString>,
        body: optional_2<Ptr<Statement>>,
    ) -> Ptr<Builtin> {
        rt::temp!(t, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, OptionalStringBasicString);
        register_declarable::<Builtin>(unique_ptr::<Builtin, default_delete<Builtin>>::with_ptr({
            let p = rt::operator_new(size_of::<Builtin>()).cast::<Builtin>();

            p.construct(
                {
                    *t.p().m() = string::new_move(external_name);
                    t.live()
                },
                {
                    *t_3.p().m() = string::new_move(readable_name);
                    t_3.live()
                },
                kind,
                flags,
                signature,
                {
                    t_2.p().construct_move_optional_move(use_counter_name);
                    t_2.live()
                },
                body,
            );
            p
        }))
    }

    pub unsafe fn declare_runtime_function(name: Ptr<string>, signature: Ptr<Signature>) -> Ptr<RuntimeFunction> {
        rt::ok!(check_already_declared::<RuntimeFunction>(name, c"runtime function".p()));
        Self::declare::<RuntimeFunction>(
            name,
            register_declarable::<RuntimeFunction>(
                unique_ptr::<RuntimeFunction, default_delete<RuntimeFunction>>::with_ptr({
                    let p = rt::operator_new(size_of::<RuntimeFunction>()).cast::<RuntimeFunction>();

                    p.construct(name, signature);
                    p
                }),
            ),
        )
    }

    pub unsafe fn declare_extern_constant(
        name: Ptr<Identifier>,
        type_: Ptr<Type>,
        value: Ptr<string>,
    ) -> Ptr<ExternConstant> {
        rt::ok!(check_already_declared::<Value>(name.value.p(), c"constant".p()));
        {
            rt::temp!(t, string);
            Self::declare_unique_ptr::<ExternConstant>(
                name.value.p(),
                unique_ptr::<ExternConstant, default_delete<ExternConstant>>::with_ptr({
                    let p = rt::operator_new(size_of::<ExternConstant>()).cast::<ExternConstant>();

                    p.construct(name, type_, {
                        *t.p().m() = string::new_copy(value);
                        t.live()
                    });
                    p
                }),
            )
        }
    }

    pub unsafe fn declare_namespace_constant(
        name: Ptr<Identifier>,
        type_: Ptr<Type>,
        body: Ptr<Expression>,
    ) -> Ptr<NamespaceConstant> {
        rt::ok!(check_already_declared::<Value>(name.value.p(), c"constant".p()));
        let mut external_name = rt::room!(string);
        GlobalContext::make_unique_name(external_name.p(), name.value.p());
        let _external_name = rt::guard(external_name.p());
        rt::scoped!(unique_ptr<NamespaceConstant, default_delete<NamespaceConstant>>, namespace_constant = {
            rt::temp!(t, string);
            unique_ptr::<NamespaceConstant, default_delete<NamespaceConstant>>::with_ptr({
                let p = rt::operator_new(size_of::<NamespaceConstant>()).cast::<NamespaceConstant>();

                p.construct(name, {
                    *t.p().m() = string::new_move(external_name.p());
                    t.live()
                }, type_, body);
                p
            })
        });
        let result: Ptr<NamespaceConstant> = namespace_constant.get();
        Self::declare_unique_ptr::<NamespaceConstant>(name.value.p(), unique_ptr::new_move(namespace_constant.p()));
        result
    }

    pub unsafe fn declare_generic_callable(
        name: Ptr<string>,
        ast_node: Ptr<GenericCallableDeclaration>,
    ) -> Ptr<GenericCallable> {
        Self::declare_unique_ptr::<GenericCallable>(
            name,
            unique_ptr::<GenericCallable, default_delete<GenericCallable>>::with_ptr({
                let p = rt::operator_new(size_of::<GenericCallable>()).cast::<GenericCallable>();

                p.construct(name, ast_node);
                p
            }),
        )
    }

    pub unsafe fn declare_generic_type(name: Ptr<string>, ast_node: Ptr<GenericTypeDeclaration>) -> Ptr<GenericType> {
        Self::declare_unique_ptr::<GenericType>(
            name,
            unique_ptr::<GenericType, default_delete<GenericType>>::with_ptr({
                let p = rt::operator_new(size_of::<GenericType>()).cast::<GenericType>();

                p.construct(name, ast_node);
                p
            }),
        )
    }

    pub unsafe fn get_generated_callable_name(ret: Ptr<string>, name: Ptr<string>, specialized_types: Ptr<TypeVector>) {
        *ret.m() = string::new_copy(name);
        let _result = rt::guard(ret);
        for type_ in rt::values(specialized_types.begin().__i, specialized_types.end().__i) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                ret.add_assign({
                    add_str(t_2.p(), c"_".p(), {
                        rt::ok!(type_.simple_name(t.p()));
                        t.live()
                    });
                    t_2.live()
                });
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn declare_operator(name: Ptr<string>, m: Ptr<Macro>) -> Ptr<Macro> {
        GlobalContext::get_default_namespace().add_declarable::<Macro>(name, m);
        m
    }
}
