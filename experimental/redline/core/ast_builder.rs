// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/ast_builder.cc

use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_Expression_ptr, vector_Node_ptr, vector_Statement_ptr, vector_SwitchCase_ptr, vector_TemplateElement_ptr,
    vector_VariableDeclarator_ptr,
};
use crate::experimental::redline::copies::lib::initializer_list::initializer_list_Statement_ptr;
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrowFunctionExpression, AssignOp, AssignmentExpression, AssignmentPattern, AwaitExpression,
    BigIntLiteral, BinaryExpression, BinaryOp, BlockStatement, BooleanLiteral, BreakStatement, CallExpression,
    ChainExpression, ClassData, ClassDeclaration, ClassExpression, ConditionalExpression, ContinueStatement,
    DoWhileStatement, EmptyStatement, Expression, ExpressionStatement, ForInStatement, ForOfStatement, ForStatement,
    FunctionData, FunctionDeclaration, FunctionExpression, Identifier, IfStatement, LabeledStatement,
    LogicalExpression, LogicalOp, MemberExpression, MetaProperty, MethodDefinition, MethodKind, NativeCallExpression,
    NewExpression, Node, NullLiteral, NumericLiteral, ObjectExpression, PrivateIdentifier, Property,
    PropertyDefinition, RegExpLiteral, RestElement, ReturnStatement, SequenceExpression, SpreadElement, Statement,
    StringLiteral, SwitchCase, SwitchStatement, TemplateLiteral, ThisExpression, ThrowStatement, TryStatement,
    UnaryExpression, UnaryOp, UpdateExpression, UpdateOp, VariableDeclaration, VariableKind, WhileStatement,
    YieldExpression, binary_op, fast_Walk_Lambda_Node_ptr_Lambda_ref_752_1c822, meta_property_kind, property_kind,
    update_op, variable_kind,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, string};
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__vector::vector::vector_string_view;

pub unsafe fn Id(t: *mut Tree, name: string_view) -> *mut Identifier {
    let id = Tree::New_Identifier(t, -1, -1);
    (*id).name = Tree::Intern(t, name);
    id
}

pub unsafe fn Num(t: *mut Tree, value: f64) -> *mut NumericLiteral {
    let n = Tree::New_NumericLiteral(t, -1, -1);
    (*n).value = value;
    n
}

pub unsafe fn Str(t: *mut Tree, value: string_view) -> *mut StringLiteral {
    let s = Tree::New_StringLiteral(t, -1, -1);
    {
        rt::temp!(t_1, string);
        string::ctor_string_view_0(t_1.p(), value, rt::zeroed!(allocator_i8));
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*s).value, t_1.live());
    }
    s
}

pub unsafe fn Bool(t: *mut Tree, value: bool) -> *mut BooleanLiteral {
    let b = Tree::New_BooleanLiteral(t, -1, -1);
    (*b).value = value;
    b
}

pub unsafe fn Null(t: *mut Tree) -> *mut NullLiteral { Tree::New_NullLiteral(t, -1, -1) }

pub unsafe fn Undefined(t: *mut Tree) -> *mut Identifier {
    Id(t, string_view { __data_: c"undefined".as_ptr(), __size_: 9 })
}

pub unsafe fn BigInt(t: *mut Tree, digits: string_view) -> *mut BigIntLiteral {
    let b = Tree::New_BigIntLiteral(t, -1, -1);
    {
        rt::temp!(t_2, string);
        rt::temp!(t_1, string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            t_1.p(),
            {
                string::ctor_string_view_0(t_2.p(), digits, rt::zeroed!(allocator_i8));
                t_2.live()
            },
            c"n".as_ptr(),
        );
        (*b).raw = Tree::Intern(t, string::to_string_view(t_1.live()));
    }
    b
}

pub unsafe fn RegExp(t: *mut Tree, pattern: string_view, flags: string_view) -> *mut RegExpLiteral {
    let r = Tree::New_RegExpLiteral(t, -1, -1);
    (*r).pattern = Tree::Intern(t, pattern);
    (*r).regexp_flags = Tree::Intern(t, flags);
    r
}

pub unsafe fn This(t: *mut Tree) -> *mut ThisExpression { Tree::New_ThisExpression(t, -1, -1) }

pub unsafe fn NewTarget(t: *mut Tree) -> *mut MetaProperty {
    let m = Tree::New_MetaProperty(t, -1, -1);
    (*m).meta_kind = meta_property_kind::kNewTarget;
    m
}

pub unsafe fn Template(
    t: *mut Tree,
    strings: *mut vector_string_view,
    expressions: *mut vector_Expression_ptr,
) -> *mut TemplateLiteral {
    let tl = Tree::New_TemplateLiteral(t, -1, -1);
    let mut i: usize = 0;
    while i < vector_string_view::size(strings) {
        let e = Tree::New_TemplateElement(t, -1, -1);
        (*e).raw = Tree::Intern(t, *vector_string_view::op_index(strings, i));
        {
            rt::temp!(t_1, string);
            string::ctor_string_view_0(t_1.p(), *vector_string_view::op_index(strings, i), rt::zeroed!(allocator_i8));
            string::__Cr_op_assign_string_ref_7549b(&raw mut (*e).cooked, t_1.live());
        }
        (*e).tail = i.wrapping_add(1) == vector_string_view::size(strings);
        vector_TemplateElement_ptr::push_back(&raw mut (*tl).quasis, &raw const e);
        i = i.wrapping_add(1);
    }
    vector_Expression_ptr::op_assign(&raw mut (*tl).expressions, expressions);
    tl
}

pub unsafe fn Array(t: *mut Tree, elements: *mut vector_Expression_ptr) -> *mut ArrayExpression {
    let a = Tree::New_ArrayExpression(t, -1, -1);
    vector_Expression_ptr::op_assign(&raw mut (*a).elements, elements);
    a
}

pub unsafe fn Object(t: *mut Tree, properties: *mut vector_Node_ptr) -> *mut ObjectExpression {
    let o = Tree::New_ObjectExpression(t, -1, -1);
    vector_Node_ptr::op_assign(&raw mut (*o).properties, properties);
    o
}

pub unsafe fn Prop(t: *mut Tree, key: string_view, value: *mut Expression) -> *mut Property {
    let p = Tree::New_Property(t, -1, -1);
    (*p).key = Id(t, key) as *mut Expression;
    (*p).value = value;
    p
}

pub unsafe fn Prop_Expression_ptr(
    t: *mut Tree,
    key: *mut Expression,
    value: *mut Expression,
    computed: bool,
) -> *mut Property {
    let p = Tree::New_Property(t, -1, -1);
    (*p).key = key;
    (*p).value = value;
    (*p).computed = computed;
    p
}

pub unsafe fn Accessor(t: *mut Tree, key: string_view, fn_: *mut FunctionExpression, getter: bool) -> *mut Property {
    let p = Prop(t, key, fn_ as *mut Expression);
    (*p).property_kind = if getter { property_kind::kGet } else { property_kind::kSet };
    p
}

pub unsafe fn Method(t: *mut Tree, key: string_view, fn_: *mut FunctionExpression) -> *mut Property {
    let p = Prop(t, key, fn_ as *mut Expression);
    (*p).method = true;
    p
}

pub unsafe fn Spread(t: *mut Tree, argument: *mut Expression) -> *mut SpreadElement {
    let s = Tree::New_SpreadElement(t, -1, -1);
    (*s).argument = argument;
    s
}

pub unsafe fn Rest(t: *mut Tree, argument: *mut Expression) -> *mut RestElement {
    let r = Tree::New_RestElement(t, -1, -1);
    (*r).argument = argument;
    r
}

pub unsafe fn WithDefault(t: *mut Tree, left: *mut Expression, right: *mut Expression) -> *mut AssignmentPattern {
    let p = Tree::New_AssignmentPattern(t, -1, -1);
    (*p).left = left;
    (*p).right = right;
    p
}

pub unsafe fn Unary(t: *mut Tree, op: UnaryOp, argument: *mut Expression) -> *mut UnaryExpression {
    let u = Tree::New_UnaryExpression(t, -1, -1);
    (*u).op = op;
    (*u).argument = argument;
    u
}

pub unsafe fn Update(t: *mut Tree, op: UpdateOp, prefix: bool, argument: *mut Expression) -> *mut UpdateExpression {
    let u = Tree::New_UpdateExpression(t, -1, -1);
    (*u).op = op;
    (*u).prefix = prefix;
    (*u).argument = argument;
    u
}

pub unsafe fn Binary(
    t: *mut Tree,
    op: BinaryOp,
    left: *mut Expression,
    right: *mut Expression,
) -> *mut BinaryExpression {
    let b = Tree::New_BinaryExpression(t, -1, -1);
    (*b).op = op;
    (*b).left = left;
    (*b).right = right;
    b
}

pub unsafe fn Logical(
    t: *mut Tree,
    op: LogicalOp,
    left: *mut Expression,
    right: *mut Expression,
) -> *mut LogicalExpression {
    let l = Tree::New_LogicalExpression(t, -1, -1);
    (*l).op = op;
    (*l).left = left;
    (*l).right = right;
    l
}

pub unsafe fn Assign(
    t: *mut Tree,
    target: *mut Expression,
    value: *mut Expression,
    op: AssignOp,
) -> *mut AssignmentExpression {
    let a = Tree::New_AssignmentExpression(t, -1, -1);
    (*a).op = op;
    (*a).left = target;
    (*a).right = value;
    a
}

pub unsafe fn Cond(
    t: *mut Tree,
    test: *mut Expression,
    consequent: *mut Expression,
    alternate: *mut Expression,
) -> *mut ConditionalExpression {
    let c = Tree::New_ConditionalExpression(t, -1, -1);
    (*c).test = test;
    (*c).consequent = consequent;
    (*c).alternate = alternate;
    c
}

pub unsafe fn Seq(t: *mut Tree, expressions: *mut vector_Expression_ptr) -> *mut SequenceExpression {
    let s = Tree::New_SequenceExpression(t, -1, -1);
    vector_Expression_ptr::op_assign(&raw mut (*s).expressions, expressions);
    s
}

pub unsafe fn Member(t: *mut Tree, object: *mut Expression, name: string_view) -> *mut MemberExpression {
    let m = Tree::New_MemberExpression(t, -1, -1);
    (*m).object = object;
    (*m).property = Id(t, name) as *mut Expression;
    m
}

pub unsafe fn Index(t: *mut Tree, object: *mut Expression, index: *mut Expression) -> *mut MemberExpression {
    let m = Tree::New_MemberExpression(t, -1, -1);
    (*m).object = object;
    (*m).property = index;
    (*m).computed = true;
    m
}

pub unsafe fn Call(t: *mut Tree, callee: *mut Expression, args: *mut vector_Expression_ptr) -> *mut CallExpression {
    let c = Tree::New_CallExpression(t, -1, -1);
    (*c).callee = callee;
    vector_Expression_ptr::op_assign(&raw mut (*c).arguments, args);
    c
}

pub unsafe fn CallMethod(
    t: *mut Tree,
    object: *mut Expression,
    name: string_view,
    args: *mut vector_Expression_ptr,
) -> *mut CallExpression {
    Call(
        t,
        Member(t, object, name) as *mut Expression,
        &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(args)).0,
    )
}

pub unsafe fn New(t: *mut Tree, callee: *mut Expression, args: *mut vector_Expression_ptr) -> *mut NewExpression {
    let n = Tree::New_NewExpression(t, -1, -1);
    (*n).callee = callee;
    vector_Expression_ptr::op_assign(&raw mut (*n).arguments, args);
    n
}

pub unsafe fn Native(t: *mut Tree, name: string_view, args: *mut vector_Expression_ptr) -> *mut NativeCallExpression {
    let n = Tree::New_NativeCallExpression(t, -1, -1);
    (*n).name = Tree::Intern(t, name);
    vector_Expression_ptr::op_assign(&raw mut (*n).arguments, args);
    n
}

pub unsafe fn Await(t: *mut Tree, argument: *mut Expression) -> *mut AwaitExpression {
    let a = Tree::New_AwaitExpression(t, -1, -1);
    (*a).argument = argument;
    a
}

pub unsafe fn Yield(t: *mut Tree, argument: *mut Expression, delegate: bool) -> *mut YieldExpression {
    let y = Tree::New_YieldExpression(t, -1, -1);
    (*y).argument = argument;
    (*y).delegate = delegate;
    y
}

pub unsafe fn Chain(t: *mut Tree, expression: *mut Expression) -> *mut ChainExpression {
    let c = Tree::New_ChainExpression(t, -1, -1);
    (*c).expression = expression;
    c
}

pub unsafe fn FillFunction(
    t: *mut Tree,
    fn_: *mut FunctionData,
    name: string_view,
    params: *mut vector_string_view,
    body: *mut vector_Statement_ptr,
    is_async: bool,
    is_generator: bool,
) {
    if !name.__Cr_empty_const_13357() {
        (*fn_).name = Id(t, name);
    }
    for param in rt::values(vector_string_view::begin(params).__i_, vector_string_view::end(params).__i_) {
        vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
            &raw mut (*fn_).params,
            &mut (Id(t, param) as *mut Expression),
        );
    }
    if !body.is_null() {
        (*fn_).body = Block(t, &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(body)).0);
    }
    (*fn_).is_async = is_async;
    (*fn_).is_generator = is_generator;
}

pub unsafe fn Function(
    t: *mut Tree,
    name: string_view,
    params: *mut vector_string_view,
    body: *mut vector_Statement_ptr,
    is_async: bool,
    is_generator: bool,
) -> *mut FunctionExpression {
    let fn_ = Tree::New_FunctionExpression(t, -1, -1);
    FillFunction(
        t,
        if fn_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*fn_).base_FunctionData },
        name,
        params,
        body,
        is_async,
        is_generator,
    );
    fn_
}

pub unsafe fn Arrow(
    t: *mut Tree,
    params: *mut vector_string_view,
    body: *mut vector_Statement_ptr,
    is_async: bool,
) -> *mut ArrowFunctionExpression {
    let fn_ = Tree::New_ArrowFunctionExpression(t, -1, -1);
    FillFunction(
        t,
        if fn_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*fn_).base_FunctionData },
        string_view::__Cr_new_41bb1(),
        params,
        body,
        is_async,
        false,
    );
    (*fn_).base_FunctionData.is_arrow = true;
    fn_
}

pub unsafe fn ArrowExpr(
    t: *mut Tree,
    params: *mut vector_string_view,
    body: *mut Expression,
    is_async: bool,
) -> *mut ArrowFunctionExpression {
    let fn_ = Tree::New_ArrowFunctionExpression(t, -1, -1);
    FillFunction(
        t,
        if fn_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*fn_).base_FunctionData },
        string_view::__Cr_new_41bb1(),
        params,
        std::ptr::null_mut::<vector_Statement_ptr>(),
        is_async,
        false,
    );
    (*fn_).base_FunctionData.is_arrow = true;
    (*fn_).base_FunctionData.expression_body = body;
    fn_
}

pub unsafe fn FunctionDecl(
    t: *mut Tree,
    name: string_view,
    params: *mut vector_string_view,
    body: *mut vector_Statement_ptr,
    is_async: bool,
    is_generator: bool,
) -> *mut FunctionDeclaration {
    let fn_ = Tree::New_FunctionDeclaration(t, -1, -1);
    FillFunction(
        t,
        if fn_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*fn_).base_FunctionData },
        name,
        params,
        body,
        is_async,
        is_generator,
    );
    fn_
}

pub unsafe fn ClassMethod(
    t: *mut Tree,
    name: string_view,
    fn_: *mut FunctionExpression,
    kind: MethodKind,
    is_static: bool,
) -> *mut MethodDefinition {
    ClassMethod_Expression_ptr(t, Id(t, name) as *mut Expression, fn_, kind, is_static)
}

pub unsafe fn ClassField(
    t: *mut Tree,
    name: string_view,
    value: *mut Expression,
    is_static: bool,
) -> *mut PropertyDefinition {
    ClassField_Expression_ptr(t, Id(t, name) as *mut Expression, value, is_static)
}

pub unsafe fn ClassMethod_Expression_ptr(
    t: *mut Tree,
    key: *mut Expression,
    fn_: *mut FunctionExpression,
    kind: MethodKind,
    is_static: bool,
) -> *mut MethodDefinition {
    let m = Tree::New_MethodDefinition(t, -1, -1);
    (*m).key = key;
    (*m).value = fn_;
    (*m).method_kind = kind;
    (*m).is_static = is_static;
    m
}

pub unsafe fn ClassField_Expression_ptr(
    t: *mut Tree,
    key: *mut Expression,
    value: *mut Expression,
    is_static: bool,
) -> *mut PropertyDefinition {
    let p = Tree::New_PropertyDefinition(t, -1, -1);
    (*p).key = key;
    (*p).value = value;
    (*p).is_static = is_static;
    p
}

pub unsafe fn PrivateId(t: *mut Tree, name: string_view) -> *mut PrivateIdentifier {
    let p = Tree::New_PrivateIdentifier(t, -1, -1);
    (*p).name = Tree::Intern(t, name);
    p
}

pub unsafe fn PrivateMember(t: *mut Tree, object: *mut Expression, name: string_view) -> *mut MemberExpression {
    let m = Tree::New_MemberExpression(t, -1, -1);
    (*m).object = object;
    (*m).property = PrivateId(t, name) as *mut Expression;
    m
}

pub unsafe fn FillClass(
    t: *mut Tree,
    cls: *mut ClassData,
    name: string_view,
    super_class: *mut Expression,
    members: *mut vector_Node_ptr,
) {
    if !name.__Cr_empty_const_13357() {
        (*cls).name = Id(t, name);
    }
    (*cls).super_class = super_class;
    (*cls).body = Tree::New_ClassBody(t, -1, -1);
    vector_Node_ptr::op_assign(&raw mut (*(*cls).body).members, members);
}

pub unsafe fn ClassDecl(
    t: *mut Tree,
    name: string_view,
    super_class: *mut Expression,
    members: *mut vector_Node_ptr,
) -> *mut ClassDeclaration {
    let cls = Tree::New_ClassDeclaration(t, -1, -1);
    FillClass(
        t,
        if cls.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*cls).base_ClassData },
        name,
        super_class,
        members,
    );
    cls
}

pub unsafe fn Class(
    t: *mut Tree,
    name: string_view,
    super_class: *mut Expression,
    members: *mut vector_Node_ptr,
) -> *mut ClassExpression {
    let cls = Tree::New_ClassExpression(t, -1, -1);
    FillClass(
        t,
        if cls.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*cls).base_ClassData },
        name,
        super_class,
        members,
    );
    cls
}

pub unsafe fn ExprStmt(t: *mut Tree, expression: *mut Expression) -> *mut ExpressionStatement {
    let s = Tree::New_ExpressionStatement(t, -1, -1);
    (*s).expression = expression;
    s
}

pub unsafe fn Declare(
    t: *mut Tree,
    kind: VariableKind,
    name: string_view,
    init: *mut Expression,
) -> *mut VariableDeclaration {
    let d = Tree::New_VariableDeclaration(t, -1, -1);
    (*d).declaration_kind = kind;
    let declarator = Tree::New_VariableDeclarator(t, -1, -1);
    (*declarator).target = Id(t, name) as *mut Expression;
    (*declarator).init = init;
    vector_VariableDeclarator_ptr::push_back(&raw mut (*d).declarations, &raw const declarator);
    d
}

pub unsafe fn Let(t: *mut Tree, name: string_view, init: *mut Expression) -> *mut VariableDeclaration {
    Declare(t, variable_kind::kLet, name, init)
}

pub unsafe fn Const(t: *mut Tree, name: string_view, init: *mut Expression) -> *mut VariableDeclaration {
    Declare(t, variable_kind::kConst, name, init)
}

pub unsafe fn Var(t: *mut Tree, name: string_view, init: *mut Expression) -> *mut VariableDeclaration {
    Declare(t, variable_kind::kVar, name, init)
}

pub unsafe fn Block(t: *mut Tree, body: *mut vector_Statement_ptr) -> *mut BlockStatement {
    let b = Tree::New_BlockStatement(t, -1, -1);
    vector_Statement_ptr::op_assign(&raw mut (*b).body, body);
    b
}

pub unsafe fn AsBlock(t: *mut Tree, statement: *mut Statement) -> *mut BlockStatement {
    let block = Node::As_BlockStatement(statement as *mut Node);
    if !block.is_null() {
        return block;
    }
    {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_1, vector_Statement_ptr);
        vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
            t_1.p(),
            initializer_list_Statement_ptr {
                __begin_: {
                    t_2 = [statement];
                    &raw const t_2
                } as *const *mut Statement,
                __size_: 1,
            },
        );
        Block(t, t_1.live())
    }
}

pub unsafe fn If(
    t: *mut Tree,
    test: *mut Expression,
    consequent: *mut Statement,
    alternate: *mut Statement,
) -> *mut IfStatement {
    let s = Tree::New_IfStatement(t, -1, -1);
    (*s).test = test;
    (*s).consequent = consequent;
    (*s).alternate = alternate;
    s
}

pub unsafe fn Return(t: *mut Tree, argument: *mut Expression) -> *mut ReturnStatement {
    let s = Tree::New_ReturnStatement(t, -1, -1);
    (*s).argument = argument;
    s
}

pub unsafe fn Throw(t: *mut Tree, argument: *mut Expression) -> *mut ThrowStatement {
    let s = Tree::New_ThrowStatement(t, -1, -1);
    (*s).argument = argument;
    s
}

pub unsafe fn For(
    t: *mut Tree,
    init: *mut Node,
    test: *mut Expression,
    update: *mut Expression,
    body: *mut Statement,
) -> *mut ForStatement {
    let s = Tree::New_ForStatement(t, -1, -1);
    (*s).init = init;
    (*s).test = test;
    (*s).update = update;
    (*s).body = body;
    s
}

pub unsafe fn CountedLoop(
    t: *mut Tree,
    counter: string_view,
    count: *mut Expression,
    body: *mut Statement,
) -> *mut ForStatement {
    For(
        t,
        &raw mut (*Let(t, counter, Num(t, 0.0) as *mut Expression)).base.base,
        Binary(t, binary_op::kLessThan, Id(t, counter) as *mut Expression, count) as *mut Expression,
        Update(t, update_op::kIncrement, false, Id(t, counter) as *mut Expression) as *mut Expression,
        body,
    )
}

pub unsafe fn While(t: *mut Tree, test: *mut Expression, body: *mut Statement) -> *mut WhileStatement {
    let s = Tree::New_WhileStatement(t, -1, -1);
    (*s).test = test;
    (*s).body = body;
    s
}

pub unsafe fn DoWhile(t: *mut Tree, body: *mut Statement, test: *mut Expression) -> *mut DoWhileStatement {
    let s = Tree::New_DoWhileStatement(t, -1, -1);
    (*s).body = body;
    (*s).test = test;
    s
}

pub unsafe fn ForOf(
    t: *mut Tree,
    kind: VariableKind,
    name: string_view,
    iterable: *mut Expression,
    body: *mut Statement,
    is_await: bool,
) -> *mut ForOfStatement {
    let s = Tree::New_ForOfStatement(t, -1, -1);
    (*s).left = &raw mut (*Declare(t, kind, name, std::ptr::null_mut::<Expression>())).base.base;
    (*s).right = iterable;
    (*s).body = body;
    (*s).is_await = is_await;
    s
}

pub unsafe fn ForIn(
    t: *mut Tree,
    kind: VariableKind,
    name: string_view,
    object: *mut Expression,
    body: *mut Statement,
) -> *mut ForInStatement {
    let s = Tree::New_ForInStatement(t, -1, -1);
    (*s).left = &raw mut (*Declare(t, kind, name, std::ptr::null_mut::<Expression>())).base.base;
    (*s).right = object;
    (*s).body = body;
    s
}

pub unsafe fn Try(
    t: *mut Tree,
    block: *mut vector_Statement_ptr,
    catch_param: string_view,
    handler: *mut vector_Statement_ptr,
    finalizer: *mut vector_Statement_ptr,
) -> *mut TryStatement {
    let s = Tree::New_TryStatement(t, -1, -1);
    (*s).block = Block(t, &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(block)).0);
    let clause = Tree::New_CatchClause(t, -1, -1);
    if !catch_param.__Cr_empty_const_13357() {
        (*clause).param = Id(t, catch_param) as *mut Expression;
    }
    (*clause).body = Block(t, &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(handler)).0);
    (*s).handler = clause;
    if !finalizer.is_null() {
        (*s).finalizer = Block(t, &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(finalizer)).0);
    }
    s
}

pub unsafe fn Switch(
    t: *mut Tree,
    discriminant: *mut Expression,
    cases: *mut vector_SwitchCase_ptr,
) -> *mut SwitchStatement {
    let s = Tree::New_SwitchStatement(t, -1, -1);
    (*s).discriminant = discriminant;
    vector_SwitchCase_ptr::op_assign(&raw mut (*s).cases, cases);
    s
}

pub unsafe fn Case(t: *mut Tree, test: *mut Expression, body: *mut vector_Statement_ptr) -> *mut SwitchCase {
    let c = Tree::New_SwitchCase(t, -1, -1);
    (*c).test = test;
    vector_Statement_ptr::op_assign(&raw mut (*c).consequent, body);
    c
}

pub unsafe fn Break(t: *mut Tree, label: string_view) -> *mut BreakStatement {
    let s = Tree::New_BreakStatement(t, -1, -1);
    if !label.__Cr_empty_const_13357() {
        (*s).label = Id(t, label);
    }
    s
}

pub unsafe fn Continue(t: *mut Tree, label: string_view) -> *mut ContinueStatement {
    let s = Tree::New_ContinueStatement(t, -1, -1);
    if !label.__Cr_empty_const_13357() {
        (*s).label = Id(t, label);
    }
    s
}

pub unsafe fn Labeled(t: *mut Tree, label: string_view, body: *mut Statement) -> *mut LabeledStatement {
    let s = Tree::New_LabeledStatement(t, -1, -1);
    (*s).label = Id(t, label);
    (*s).body = body;
    s
}

pub unsafe fn Empty(t: *mut Tree) -> *mut EmptyStatement { Tree::New_EmptyStatement(t, -1, -1) }

pub unsafe fn Anchor(node: *mut Node, anchor: i32) {
    fast_Walk_Lambda_Node_ptr_Lambda_ref_752_1c822(node, &mut Anchor_Lambda { anchor });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anchor_Lambda {
    pub anchor: i32,
}

impl Anchor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        (*n).start = (*this).anchor;
        (*n).end = (*this).anchor;
        true
    }
}
