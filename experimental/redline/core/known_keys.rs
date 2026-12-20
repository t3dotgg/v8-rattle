// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/known_keys.cc

use crate::experimental::redline::core_::builder::{Builder, KnownKey, js_type};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    AssignmentExpression, ClassBody, ClassData, ClassDeclaration, ClassExpression, Expression, ExpressionStatement,
    FunctionData, FunctionDeclaration, FunctionExpression, Identifier, MemberExpression, MethodDefinition,
    NewExpression, Node, NumericLiteral, ObjectExpression, Property, PropertyDefinition, RestElement, Statement,
    StringLiteral, ThisExpression, VariableDeclarator, assign_op, method_kind, property_kind,
};
use crate::experimental::redline::fast::scope::{Binding, ScopeAnalysis};
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Identifier_ptr_0287e, __Cr_vector_Node_ptr_bfb49,
    __Cr_vector_Statement_ptr_35b77, vector_KnownKey,
};
use crate::lib::string::basic_string;
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::third_party::libc__::src::src::string::to_string_isize;

pub static kKnownKeysMaxClassDepth: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kKnownKeysMaxClassDepth() {
    Tunable::ctor(
        kKnownKeysMaxClassDepth.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.known_keys.max_class_depth".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        8.0,
        0.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most superclasses whose members count as known keys of a class and of its instances".as_ptr(),
            __size_: 83,
            _of: std::marker::PhantomData,
        },
    );
}

/// The number of parameters before a rest parameter.
pub unsafe fn Arity(fn_: *const FunctionData) -> i32 {
    if fn_.is_null() {
        return -1;
    }
    let mut n: i32 = 0;
    let mut begin_1 = __Cr_vector_Expression_ptr_1a37f::begin_const(&raw const (*fn_).params);
    let end_1 = __Cr_vector_Expression_ptr_1a37f::end_const(&raw const (*fn_).params);
    while !__Cr_op_eq_T_T_1f82b::<*mut Expression>(begin_1, end_1) {
        let param = *begin_1.op_deref() as *const Expression;
        if (*param).base.Is::<{ RestElement::kKind }>() {
            break;
        }
        n = n.wrapping_add(1);
        __wrap_iter::<*const *mut Expression>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    n
}

/// Adds the keys of the `this.<name> = value` statements at the top level of
/// the body of `fn`.
pub unsafe fn AddThisStores(tree: *mut Tree, fn_: *const FunctionData, on_instance: bool, keys: *mut vector_KnownKey) {
    if fn_.is_null() || (*fn_).body.is_null() {
        return;
    }
    let mut begin_1 = __Cr_vector_Statement_ptr_35b77::begin(&raw mut (*(*fn_).body).body);
    let end_1 = __Cr_vector_Statement_ptr_35b77::end(&raw mut (*(*fn_).body).body);
    while !__Cr_op_eq_T_T_bc68b::<*mut Statement>(begin_1, end_1) {
        'next: {
            let statement = *begin_1.op_deref() as *const Statement;
            let expression =
                Node::As_const::<ExpressionStatement, { ExpressionStatement::kKind }>(statement as *const Node);
            if expression.is_null() {
                break 'next;
            }
            let assign = Node::As::<AssignmentExpression, { AssignmentExpression::kKind }>(
                (*expression).expression as *mut Node,
            ) as *const AssignmentExpression;
            if assign.is_null() || (*assign).op != assign_op::kAssign {
                break 'next;
            }
            let member = Node::As::<MemberExpression, { MemberExpression::kKind }>((*assign).left as *mut Node)
                as *const MemberExpression;
            if member.is_null() || !(*(*member).object).base.Is::<{ ThisExpression::kKind }>() {
                break 'next;
            }
            let name = KeyName(tree, (*member).property, (*member).computed);
            if !name.empty() {
                AddKnownKey(
                    keys,
                    &KnownKey {
                        name,
                        type_: Builder::GuessType_Expression_ptr((*assign).right),
                        arity: -1,
                        on_instance,
                    },
                );
            }
        }
        __wrap_iter::<*mut *mut Statement>::__Cr_op_inc_0be8d(&raw mut begin_1);
    }
}

/// The class that `binding` names, or nullptr.
pub unsafe fn ClassOfBinding(binding: *const Binding) -> *const ClassData {
    let declaration = (*binding).declaration;
    if declaration.is_null() {
        return std::ptr::null::<ClassData>();
    }
    let cls = Node::As::<ClassDeclaration, { ClassDeclaration::kKind }>(declaration);
    if !cls.is_null() {
        return if cls.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*cls).base_ClassData };
    }
    let cls = Node::As::<ClassExpression, { ClassExpression::kKind }>(declaration);
    if !cls.is_null() {
        return if cls.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*cls).base_ClassData };
    }
    let declarator = Node::As::<VariableDeclarator, { VariableDeclarator::kKind }>(declaration);
    if !declarator.is_null() {
        if (*declarator).target == (*binding).identifier as *mut Expression && !(*declarator).init.is_null() {
            let p_ = Node::As::<ClassExpression, { ClassExpression::kKind }>((*declarator).init as *mut Node);
            return if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData };
        }
    }
    std::ptr::null::<ClassData>()
}

/// Adds the keys of `cls` and of its superclasses that the program declares.
/// The keys of a subclass replace the keys of its superclasses.
pub unsafe fn AddClassChainKeys(builder: *mut Builder, mut cls: *const ClassData, keys: *mut vector_KnownKey) {
    let mut depth: i32 = 0;
    while !cls.is_null() && depth <= Tunable::AsInt(kKnownKeysMaxClassDepth.p()) {
        {
            let mut own = vector_KnownKey::new();
            let _own = rt::guard(&raw mut own);
            AddClassKeys(Builder::tree(builder), (*cls).body, &raw mut own);
            for key in rt::each(vector_KnownKey::begin(&raw mut own).__i_, vector_KnownKey::end(&raw mut own).__i_) {
                let mut shadowed = false;
                for known in rt::each(vector_KnownKey::begin(keys).__i_, vector_KnownKey::end(keys).__i_) {
                    shadowed = shadowed
                        || (op_eq_i8_char_traits_i8_1((*known).name, (*key).name)
                            && (*known).on_instance == (*key).on_instance);
                }
                if !shadowed {
                    vector_KnownKey::__Cr_push_back_T_e0fab(keys, key);
                }
            }
            let super_name = if !(*cls).super_class.is_null() {
                Node::As::<Identifier, { Identifier::kKind }>((*cls).super_class as *mut Node)
            } else {
                std::ptr::null_mut::<Identifier>()
            } as *const Identifier;
            let super_binding = if !super_name.is_null() {
                ScopeAnalysis::BindingOf(Builder::scopes(builder), super_name)
            } else {
                std::ptr::null_mut::<Binding>()
            } as *const Binding;
            cls = if !super_binding.is_null() { ClassOfBinding(super_binding) } else { std::ptr::null::<ClassData>() };
        }
        depth = depth.wrapping_add(1);
    }
}

// The property keys that the program text gives a value: the keys of an
// object literal, the members of a class and the stores `x.p = v`. The
// Builder derives BindingInfo::keys with these functions, and generators
// record the keys of the values that they declare.

/// The name of a property key that is not computed or that is a literal: an
/// identifier, a string or an integer. Empty for other keys, for example
/// private names. Interns the name in `tree`.
pub unsafe fn KeyName(
    tree: *mut Tree,
    key: *const Expression,
    computed: bool,
) -> basic_string_view<i8, char_traits_i8> {
    if key.is_null() {
        return basic_string_view::<i8, char_traits_i8>::new();
    }
    let id = Node::As_const::<Identifier, { Identifier::kKind }>(key as *const Node);
    if !id.is_null() {
        return if computed { basic_string_view::<i8, char_traits_i8>::new() } else { (*id).name };
    }
    let text = Node::As_const::<StringLiteral, { StringLiteral::kKind }>(key as *const Node);
    if !text.is_null() {
        return Tree::Intern(tree, <basic_string<i8>>::to_string_view(&raw const (*text).value));
    }
    let number = Node::As_const::<NumericLiteral, { NumericLiteral::kKind }>(key as *const Node);
    if !number.is_null() {
        let value = (*number).value;
        // Integers only: they are the names that the printer and the parser
        // agree on without a number-to-string conversion.
        if value >= 0.0 && value < 1e15 && value == rt::math::floor(value) {
            return {
                rt::temp!(t_1, basic_string<i8>);
                to_string_isize(t_1.p(), rt::f64_to_isize(value));
                Tree::Intern(tree, <basic_string<i8>>::to_string_view(t_1.live()))
            };
        }
    }
    basic_string_view::<i8, char_traits_i8>::new()
}

/// Adds `key` to `keys`. A key that is already there takes the type of the
/// later fact: the type of the last store is the type of the property.
pub unsafe fn AddKnownKey(keys: *mut vector_KnownKey, key: *const KnownKey) {
    for known in rt::each(vector_KnownKey::begin(keys).__i_, vector_KnownKey::end(keys).__i_) {
        if op_eq_i8_char_traits_i8_1((*known).name, (*key).name) && (*known).on_instance == (*key).on_instance {
            (*known).type_ = (*key).type_;
            (*known).arity = (*key).arity;
            return;
        }
    }
    vector_KnownKey::__Cr_push_back_T_e0fab(keys, key);
}

/// Adds the keys of an object literal.
pub unsafe fn AddObjectLiteralKeys(tree: *mut Tree, object: *const ObjectExpression, keys: *mut vector_KnownKey) {
    let mut begin_1 = __Cr_vector_Node_ptr_bfb49::begin_const(&raw const (*object).properties);
    let end_1 = __Cr_vector_Node_ptr_bfb49::end_const(&raw const (*object).properties);
    while !__Cr_op_eq_T_T_1f82b::<*mut Node>(begin_1, end_1) {
        'next: {
            let node = *begin_1.op_deref() as *const Node;
            let property = Node::As_const::<Property, { Property::kKind }>(node);
            if property.is_null() {
                // a spread
                break 'next;
            }
            let name = KeyName(tree, (*property).key, (*property).computed);
            // `__proto__: v` sets the prototype and makes no property.
            if name.empty()
                || (op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"__proto__".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                ) && !(*property).computed)
            {
                break 'next;
            }
            if (*property).method {
                let p_ = Node::As::<FunctionExpression, { FunctionExpression::kKind }>((*property).value as *mut Node);
                AddKnownKey(
                    keys,
                    &KnownKey {
                        name,
                        type_: js_type::kFunction,
                        arity: Arity(if p_.is_null() {
                            std::ptr::null_mut::<FunctionData>()
                        } else {
                            &raw mut (*p_).base_FunctionData
                        }),
                        on_instance: false,
                    },
                );
            } else if (*property).property_kind != property_kind::kInit {
                AddKnownKey(keys, &KnownKey { name, type_: js_type::kUnknown, arity: -1, on_instance: false });
            } else {
                AddKnownKey(
                    keys,
                    &KnownKey {
                        name,
                        type_: Builder::GuessType_Expression_ptr((*property).value),
                        arity: -1,
                        on_instance: false,
                    },
                );
            }
        }
        __wrap_iter::<*const *mut Node>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
}

/// Adds the public keys of a class: static keys, and the keys of its
/// instances (on_instance), with the `this.x = v` stores of its constructor.
pub unsafe fn AddClassKeys(tree: *mut Tree, body: *const ClassBody, keys: *mut vector_KnownKey) {
    let mut begin_1 = __Cr_vector_Node_ptr_bfb49::begin_const(&raw const (*body).members);
    let end_1 = __Cr_vector_Node_ptr_bfb49::end_const(&raw const (*body).members);
    while !__Cr_op_eq_T_T_1f82b::<*mut Node>(begin_1, end_1) {
        'next: {
            let member = *begin_1.op_deref() as *const Node;
            let field = Node::As_const::<PropertyDefinition, { PropertyDefinition::kKind }>(member);
            if !field.is_null() {
                let name = KeyName(tree, (*field).key, (*field).computed);
                if !name.empty() {
                    // A field without an initializer holds undefined.
                    AddKnownKey(
                        keys,
                        &KnownKey {
                            name,
                            type_: if !(*field).value.is_null() {
                                Builder::GuessType_Expression_ptr((*field).value)
                            } else {
                                js_type::kNullish
                            },
                            arity: -1,
                            on_instance: !(*field).is_static,
                        },
                    );
                }
                break 'next;
            }
            let method = Node::As_const::<MethodDefinition, { MethodDefinition::kKind }>(member);
            if method.is_null() {
                // a static block
                break 'next;
            }
            if (*method).method_kind == method_kind::kConstructor {
                AddThisStores(
                    tree,
                    if (*method).value.is_null() {
                        std::ptr::null_mut::<FunctionData>()
                    } else {
                        &raw mut (*(*method).value).base_FunctionData
                    },
                    true,
                    keys,
                );
                break 'next;
            }
            let name = KeyName(tree, (*method).key, (*method).computed);
            if name.empty() {
                break 'next;
            }
            if (*method).method_kind == method_kind::kMethod {
                AddKnownKey(
                    keys,
                    &KnownKey {
                        name,
                        type_: js_type::kFunction,
                        arity: Arity(if (*method).value.is_null() {
                            std::ptr::null_mut::<FunctionData>()
                        } else {
                            &raw mut (*(*method).value).base_FunctionData
                        }),
                        on_instance: !(*method).is_static,
                    },
                );
            } else {
                AddKnownKey(
                    keys,
                    &KnownKey { name, type_: js_type::kUnknown, arity: -1, on_instance: !(*method).is_static },
                );
            }
        }
        __wrap_iter::<*const *mut Node>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
}

/// Adds to `keys` the keys of the instances of a class. These are the keys
/// of `class_keys` that are on_instance. The copies are not on_instance.
pub unsafe fn AddInstanceKeys(class_keys: *const vector_KnownKey, keys: *mut vector_KnownKey) {
    for key in rt::each(vector_KnownKey::begin_const(class_keys).__i_, vector_KnownKey::end_const(class_keys).__i_) {
        if (*key).on_instance {
            let mut own = *key;
            own.on_instance = false;
            AddKnownKey(keys, &raw const own);
        }
    }
}

/// The keys of the value of `binding`, derived from the program text. They
/// come from its initializer (an object literal, a class or `new C(...)` of
/// a known class) and from the stores `binding.p = v`.
pub unsafe fn DeriveKnownKeys(builder: *mut Builder, binding: *const Binding, keys: *mut vector_KnownKey) {
    let tree = Builder::tree(builder);
    let cls = ClassOfBinding(binding);
    if !cls.is_null() {
        AddClassChainKeys(builder, cls, keys);
    } else if !(*binding).declaration.is_null() {
        let declarator = Node::As::<VariableDeclarator, { VariableDeclarator::kKind }>((*binding).declaration)
            as *const VariableDeclarator;
        let init = if !declarator.is_null() && (*declarator).target == (*binding).identifier as *mut Expression {
            (*declarator).init
        } else {
            std::ptr::null_mut::<Expression>()
        } as *const Expression;
        if !init.is_null() {
            let object = Node::As_const::<ObjectExpression, { ObjectExpression::kKind }>(init as *const Node);
            if !object.is_null() {
                AddObjectLiteralKeys(tree, object, keys);
            } else {
                let construct = Node::As_const::<NewExpression, { NewExpression::kKind }>(init as *const Node);
                if !construct.is_null() {
                    let callee = Node::As::<Identifier, { Identifier::kKind }>((*construct).callee as *mut Node)
                        as *const Identifier;
                    let target = if !callee.is_null() {
                        ScopeAnalysis::BindingOf(Builder::scopes(builder), callee)
                    } else {
                        std::ptr::null_mut::<Binding>()
                    } as *const Binding;
                    if !target.is_null() {
                        let target_class = ClassOfBinding(target);
                        if !target_class.is_null() {
                            let mut class_keys = vector_KnownKey::new();
                            let _class_keys = rt::guard(&raw mut class_keys);
                            AddClassChainKeys(builder, target_class, &raw mut class_keys);
                            AddInstanceKeys(&raw const class_keys, keys);
                        } else if !(*target).declaration.is_null() {
                            // A constructor function: its `this.x = v` stores.
                            let p_ =
                                Node::As::<FunctionDeclaration, { FunctionDeclaration::kKind }>((*target).declaration);
                            AddThisStores(
                                tree,
                                if p_.is_null() {
                                    std::ptr::null_mut::<FunctionData>()
                                } else {
                                    &raw mut (*p_).base_FunctionData
                                },
                                false,
                                keys,
                            );
                        }
                    }
                }
            }
        }
    }
    // The stores `binding.p = v` anywhere in the program.
    for reference in rt::values(
        __Cr_vector_Identifier_ptr_0287e::begin_const(&raw const (*binding).references).__i_,
        __Cr_vector_Identifier_ptr_0287e::end_const(&raw const (*binding).references).__i_,
    ) {
        let parent = Builder::ParentOf(builder, &raw mut (*reference).base.base);
        let member: *mut MemberExpression = if !parent.is_null() {
            Node::As::<MemberExpression, { MemberExpression::kKind }>(parent)
        } else {
            std::ptr::null_mut::<MemberExpression>()
        };
        if member.is_null() || (*member).object != reference as *mut Expression {
            continue;
        }
        let grandparent = Builder::ParentOf(builder, &raw mut (*member).base.base);
        let assign: *mut AssignmentExpression = if !grandparent.is_null() {
            Node::As::<AssignmentExpression, { AssignmentExpression::kKind }>(grandparent)
        } else {
            std::ptr::null_mut::<AssignmentExpression>()
        };
        if assign.is_null() || (*assign).left != member as *mut Expression {
            continue;
        }
        let name = KeyName(tree, (*member).property, (*member).computed);
        if !name.empty() {
            AddKnownKey(
                keys,
                &KnownKey {
                    name,
                    type_: if (*assign).op == assign_op::kAssign {
                        Builder::GuessType_Expression_ptr((*assign).right)
                    } else {
                        js_type::kUnknown
                    },
                    arity: -1,
                    on_instance: false,
                },
            );
        }
    }
}
