// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/known_keys.cc

use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Statement_ptr_ptr, __wrap_iter_const_Expression_ptr_ptr, __wrap_iter_const_Node_ptr_ptr,
    op_eq___wrap_iter_Statement_ptr_ptr_ref, op_eq___wrap_iter_const_Expression_ptr_ptr_ref,
    op_eq___wrap_iter_const_Node_ptr_ptr_ref,
};
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_Expression_ptr, vector_Identifier_ptr, vector_KnownKey, vector_Node_ptr, vector_Statement_ptr,
};
use crate::experimental::redline::core_::builder::{Builder, KnownKey, js_type};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    AssignmentExpression, ClassBody, ClassData, Expression, FunctionData, Identifier, MemberExpression, Node,
    ObjectExpression, Statement, VariableDeclarator, assign_op, method_kind, property_kind,
};
use crate::experimental::redline::fast::scope::{Binding, ScopeAnalysis};
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::string::string;
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::third_party::libc__::src::src::string::to_string_isize;

pub static kKnownKeysMaxClassDepth: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kKnownKeysMaxClassDepth() {
    Tunable::ctor(
        kKnownKeysMaxClassDepth.p(),
        string_view { __data_: c"codegen.known_keys.max_class_depth".as_ptr(), __size_: 34 },
        8.0,
        0.0,
        64.0,
        string_view {
            __data_: c"most superclasses whose members count as known keys of a class and of its instances".as_ptr(),
            __size_: 83,
        },
    );
}

// The number of parameters before a rest parameter.
pub unsafe fn Arity(fn_: *const FunctionData) -> i32 {
    if fn_.is_null() {
        return -1;
    }
    let mut n: i32 = 0;
    let range_1: *const vector_Expression_ptr = &raw const (*fn_).params;
    let mut begin_1 = vector_Expression_ptr::begin_const(range_1);
    let end_1 = vector_Expression_ptr::end_const(range_1);
    while !op_eq___wrap_iter_const_Expression_ptr_ptr_ref(begin_1, end_1) {
        let param = *begin_1.op_deref() as *const Expression;
        if (*param).base.Is_RestElement() {
            break;
        }
        n = n.wrapping_add(1);
        __wrap_iter_const_Expression_ptr_ptr::op_inc(&raw mut begin_1);
    }
    n
}

// Adds the keys of the `this.<name> = value` statements at the top level of
// the body of `fn`.
pub unsafe fn AddThisStores(tree: *mut Tree, fn_: *const FunctionData, on_instance: bool, keys: *mut vector_KnownKey) {
    if fn_.is_null() || (*fn_).body.is_null() {
        return;
    }
    let range_1: *mut vector_Statement_ptr = &raw mut (*(*fn_).body).body;
    let mut begin_1 = vector_Statement_ptr::begin(range_1);
    let end_1 = vector_Statement_ptr::end(range_1);
    while !op_eq___wrap_iter_Statement_ptr_ptr_ref(begin_1, end_1) {
        'next: {
            let statement = *begin_1.op_deref() as *const Statement;
            let expression = Node::As_ExpressionStatement_const(statement as *const Node);
            if expression.is_null() {
                break 'next;
            }
            let assign =
                Node::As_AssignmentExpression((*expression).expression as *mut Node) as *const AssignmentExpression;
            if assign.is_null() || (*assign).op != assign_op::kAssign {
                break 'next;
            }
            let member = Node::As_MemberExpression((*assign).left as *mut Node) as *const MemberExpression;
            if member.is_null() || !(*(*member).object).base.Is_ThisExpression() {
                break 'next;
            }
            let name = KeyName(tree, (*member).property, (*member).computed);
            if !name.__Cr_empty_const_13357() {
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
        __wrap_iter_Statement_ptr_ptr::op_inc(&raw mut begin_1);
    }
}

// The class that `binding` names, or nullptr.
pub unsafe fn ClassOfBinding(binding: *const Binding) -> *const ClassData {
    let declaration = (*binding).declaration;
    if declaration.is_null() {
        return std::ptr::null::<ClassData>();
    }
    let cls = Node::As_ClassDeclaration(declaration);
    if !cls.is_null() {
        return if cls.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*cls).base_ClassData };
    }
    let cls = Node::As_ClassExpression(declaration);
    if !cls.is_null() {
        return if cls.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*cls).base_ClassData };
    }
    let declarator = Node::As_VariableDeclarator(declaration);
    if !declarator.is_null() {
        if (*declarator).target == (*binding).identifier as *mut Expression && !(*declarator).init.is_null() {
            let p_ = Node::As_ClassExpression((*declarator).init as *mut Node);
            return if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData };
        }
    }
    std::ptr::null::<ClassData>()
}

// Adds the keys of `cls` and of its superclasses that the program declares.
// The keys of a subclass replace the keys of its superclasses.
pub unsafe fn AddClassChainKeys(builder: *mut Builder, mut cls: *const ClassData, keys: *mut vector_KnownKey) {
    let mut depth: i32 = 0;
    while !cls.is_null() && depth <= Tunable::AsInt(kKnownKeysMaxClassDepth.p()) {
        {
            let mut own = vector_KnownKey::new();
            let _own = rt::guard(&raw mut own);
            AddClassKeys(Builder::tree(builder), (*cls).body, &raw mut own);
            for key in rt::each(vector_KnownKey::begin(&raw mut own).__i_, vector_KnownKey::end(&raw mut own).__i_) {
                let mut shadowed: bool = false;
                let range_2: *mut vector_KnownKey = keys;
                for known in rt::each(vector_KnownKey::begin(range_2).__i_, vector_KnownKey::end(range_2).__i_) {
                    shadowed = shadowed
                        || (op_eq_i8_char_traits_i8_1((*known).name, (*key).name)
                            && (*known).on_instance == (*key).on_instance);
                }
                if !shadowed {
                    vector_KnownKey::push_back(keys, key);
                }
            }
            let super_name = if !(*cls).super_class.is_null() {
                Node::As_Identifier((*cls).super_class as *mut Node)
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

pub unsafe fn KeyName(tree: *mut Tree, key: *const Expression, computed: bool) -> string_view {
    if key.is_null() {
        return string_view::__Cr_new_41bb1();
    }
    let id = Node::As_Identifier_const(key as *const Node);
    if !id.is_null() {
        return if computed { string_view::__Cr_new_41bb1() } else { (*id).name };
    }
    let text = Node::As_StringLiteral_const(key as *const Node);
    if !text.is_null() {
        return Tree::Intern(tree, string::to_string_view(&raw const (*text).value));
    }
    let number = Node::As_NumericLiteral_const(key as *const Node);
    if !number.is_null() {
        let value = (*number).value;
        // Integers only: they are the names that the printer and the parser
        // agree on without a number-to-string conversion.
        if value >= 0.0 && value < 1e15 && value == rt::math::floor(value) {
            return {
                rt::temp!(t_1, string);
                to_string_isize(t_1.p(), rt::f64_to_isize(value));
                Tree::Intern(tree, string::to_string_view(t_1.live()))
            };
        }
    }
    string_view::__Cr_new_41bb1()
}

pub unsafe fn AddKnownKey(keys: *mut vector_KnownKey, key: *const KnownKey) {
    let range_1: *mut vector_KnownKey = keys;
    for known in rt::each(vector_KnownKey::begin(range_1).__i_, vector_KnownKey::end(range_1).__i_) {
        if op_eq_i8_char_traits_i8_1((*known).name, (*key).name) && (*known).on_instance == (*key).on_instance {
            (*known).type_ = (*key).type_;
            (*known).arity = (*key).arity;
            return;
        }
    }
    vector_KnownKey::push_back(keys, key);
}

pub unsafe fn AddObjectLiteralKeys(tree: *mut Tree, object: *const ObjectExpression, keys: *mut vector_KnownKey) {
    let range_1: *const vector_Node_ptr = &raw const (*object).properties;
    let mut begin_1 = vector_Node_ptr::begin_const(range_1);
    let end_1 = vector_Node_ptr::end_const(range_1);
    while !op_eq___wrap_iter_const_Node_ptr_ptr_ref(begin_1, end_1) {
        'next: {
            let node = *begin_1.op_deref() as *const Node;
            let property = Node::As_Property_const(node);
            if property.is_null() {
                break 'next;
            }
            let name = KeyName(tree, (*property).key, (*property).computed);
            // `__proto__: v` sets the prototype and makes no property.
            if name.__Cr_empty_const_13357()
                || (op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"__proto__".as_ptr(), __size_: 9 })
                    && !(*property).computed)
            {
                break 'next;
            }
            if (*property).method {
                let p_ = Node::As_FunctionExpression((*property).value as *mut Node);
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
        __wrap_iter_const_Node_ptr_ptr::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn AddClassKeys(tree: *mut Tree, body: *const ClassBody, keys: *mut vector_KnownKey) {
    let range_1: *const vector_Node_ptr = &raw const (*body).members;
    let mut begin_1 = vector_Node_ptr::begin_const(range_1);
    let end_1 = vector_Node_ptr::end_const(range_1);
    while !op_eq___wrap_iter_const_Node_ptr_ptr_ref(begin_1, end_1) {
        'next: {
            let member = *begin_1.op_deref() as *const Node;
            let field = Node::As_PropertyDefinition(member);
            if !field.is_null() {
                let name = KeyName(tree, (*field).key, (*field).computed);
                if !name.__Cr_empty_const_13357() {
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
            let method = Node::As_MethodDefinition_const(member);
            if method.is_null() {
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
            if name.__Cr_empty_const_13357() {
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
        __wrap_iter_const_Node_ptr_ptr::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn AddInstanceKeys(class_keys: *const vector_KnownKey, keys: *mut vector_KnownKey) {
    for key in rt::each(vector_KnownKey::begin_const(class_keys).__i_, vector_KnownKey::end_const(class_keys).__i_) {
        if (*key).on_instance {
            let mut own = *key;
            own.on_instance = false;
            AddKnownKey(keys, &raw const own);
        }
    }
}

pub unsafe fn DeriveKnownKeys(builder: *mut Builder, binding: *const Binding, keys: *mut vector_KnownKey) {
    let tree = Builder::tree(builder);
    let cls = ClassOfBinding(binding);
    if !cls.is_null() {
        AddClassChainKeys(builder, cls, keys);
    } else if !(*binding).declaration.is_null() {
        let declarator = Node::As_VariableDeclarator((*binding).declaration) as *const VariableDeclarator;
        let init = if !declarator.is_null() && (*declarator).target == (*binding).identifier as *mut Expression {
            (*declarator).init
        } else {
            std::ptr::null_mut::<Expression>()
        } as *const Expression;
        if !init.is_null() {
            let object = Node::As_ObjectExpression_const(init as *const Node);
            if !object.is_null() {
                AddObjectLiteralKeys(tree, object, keys);
            } else {
                let construct = Node::As_NewExpression_const(init as *const Node);
                if !construct.is_null() {
                    let callee = Node::As_Identifier((*construct).callee as *mut Node) as *const Identifier;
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
                            let p_ = Node::As_FunctionDeclaration((*target).declaration);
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
    let range_1: *const vector_Identifier_ptr = &raw const (*binding).references;
    for reference in
        rt::values(vector_Identifier_ptr::begin_const(range_1).__i_, vector_Identifier_ptr::end_const(range_1).__i_)
    {
        let parent = Builder::ParentOf(builder, &raw mut (*reference).base.base);
        let member: *mut MemberExpression = if !parent.is_null() {
            Node::As_MemberExpression(parent)
        } else {
            std::ptr::null_mut::<MemberExpression>()
        };
        if member.is_null() || (*member).object != reference as *mut Expression {
            continue;
        }
        let grandparent = Builder::ParentOf(builder, &raw mut (*member).base.base);
        let assign: *mut AssignmentExpression = if !grandparent.is_null() {
            Node::As_AssignmentExpression(grandparent)
        } else {
            std::ptr::null_mut::<AssignmentExpression>()
        };
        if assign.is_null() || (*assign).left != member as *mut Expression {
            continue;
        }
        let name = KeyName(tree, (*member).property, (*member).computed);
        if !name.__Cr_empty_const_13357() {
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
