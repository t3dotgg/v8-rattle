// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/types.cc, src/torque/types.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__algorithm::reverse::__Cr_reverse_T_T_54_dcdc1;
use crate::lib::__iterator::back_insert_iterator::back_inserter;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::comparison::__Cr_op_eq_T_nullopt_t_129_142c9;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    MaybeSpecializationKey, __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_NameAndType_0,
    __optional_move_base_tuple_usize_string_0, __optional_storage_base_ClassFieldIndexInfo,
    __optional_storage_base_tuple_usize_string, optional_pair_i32_i32, optional_string,
};
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_const_Type_ptr_01d5,
    __tree_const_iterator_string_3d7e, __tree_iterator_346a, __tree_node_string_void_ptr,
};
use crate::lib::__tuple::ignore::ignore_;
use crate::lib::__utility::pair::pair_const_string_61c3;
use crate::lib::__vector::vector::{
    LabelDeclarationVector, __Cr_vector_Expression_ptr_8aae8, __Cr_vector_Identifier_ptr_91199,
    __Cr_vector_Statement_ptr_8e4f4, vector_BitField, vector_Field, vector_Method_ptr, vector_TypeChecker,
    vector_TypeExpression_ptr, vector_VisitResult, vector_const_AggregateType_ptr, vector_const_Type_ptr,
    vector_string,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_string_const_AggregateType_ptr};
use crate::lib::set::{set_const_Type_ptr_TypeLess, set_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::lib::tuple::{tuple_usize_ref___ignore_type_ref, tuple_usize_string};
use crate::opaque::__value_type_string_const_AggregateType_ptr;
use crate::src::base::bits::WhichPowerOfTwo_usize;
use crate::src::base::contextual::ContextualVariable_Scope;
use crate::src::base::flags::{Flags, base_op_and_T_T_10d27};
use crate::src::base::hashing::base_hash_value_T_275_ea9b3;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{kDoubleSize, kInt32Size, kInt64Size, kUInt16Size, kUInt64Size, kUInt8Size};
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::ast::{
    AssignmentExpression, AstNode, BitFieldStructDeclaration, ClassDeclaration, ClassFieldIndexInfo, Expression,
    Identifier, IdentifierExpression, InstanceTypeConstraints, MakeCallExpression,
    MakeCallExpression_IdentifierExpression_ptr, MakeConstDeclarationStatement, MakeFieldAccessExpression,
    MakeIdentifierExpression, MakeIdentifierExpression_vector_string, MakeNode, MakeNode_5b97, MakeNode_5dae,
    MakeNode_65c2, MakeNode_810f, MakeNode_BlockStatement_06aa, MakeNode_Identifier_const_i8_ptr,
    MakeNode_ReturnStatement_Expression_ptr, MakeNode_StringLiteralExpression_string, MakeNode_da61, MakeNode_f263,
    Statement, StructDeclaration, TypeExpression,
};
use crate::src::torque::constants::{
    CONSTEXPR_BOOL_TYPE_STRING, FLOAT32_TYPE_STRING, FLOAT64_TYPE_STRING, FieldSynchronization, NEVER_TYPE_STRING,
    VOID_TYPE_STRING, abstract_type_flag, class_flag, struct_flag,
};
use crate::src::torque::copies::lib::__algorithm::copy_if::copy_if_0b51;
use crate::src::torque::copies::lib::__algorithm::sort::sort___wrap_iter_ObjectSlotKind_ptr;
use crate::src::torque::copies::lib::__optional::comparison::{
    op_eq_StackRange_StackRange_0, op_eq_string_string_0, op_ne_f6c6,
};
use crate::src::torque::copies::lib::__vector::comparison::op_eq_const_Type_ptr_2185;
use crate::src::torque::copies::lib::__vector::vector::vector_ObjectSlotKind;
use crate::src::torque::copies::lib::set::op_eq_const_Type_ptr_2b8f;
use crate::src::torque::copies::lib::tuple::{
    get_0_usize_string_1102, make_tuple_usize_ref_string_ref, tie_usize_const___ignore_type,
};
use crate::src::torque::copies::src::base::hashing::hash_combine_usize_const_Type_ptr;
use crate::src::torque::declarable::{
    Callable, CurrentScope, Declarable, GenericType, Macro, Method, Namespace, Scope, TorqueMacro, TypeAlias,
};
use crate::src::torque::declarations::Declarations;
use crate::src::torque::global_context::{GlobalContext, TargetArchitecture};
use crate::src::torque::kythe_data::KytheData;
use crate::src::torque::source_positions::{CurrentSourcePosition, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::type_visitor::TypeVisitor;
use crate::src::torque::utils::{
    BottomOffset, CamelifyString, EraseIf_7d0e, Error_i8_array_ref_0a74, Error_i8_array_ref_80,
    Error_i8_array_ref_Type_ref_i8_array_ref_80, MessageBuilder, PrintCommaSeparatedList_vector_const_Type_ptr,
    ReportError, ReportError_i8_array_ref_AbstractType_ref, ReportError_string, ReportError_string_ref_5b24,
    ReportError_string_ref_96b2, ResidueClass, StackRange, StringLiteralQuote, StringStartsWith,
    ToString_i8_array_ref_Type_ref_40, torque_Error_i8_array_ref_string_ref_i8_array_ref_80_a32d1,
    torque_ReportError_i8_array_ref_string_ref_95_63f03,
    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_95_18edb,
    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_21e9d,
    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_4c997,
};
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::offset_of;

impl Type {
    /// This custom copy constructor doesn't copy aliases_ and id_ because they
    /// should be distinct for each type.
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        *(this as *mut TypeBase) = TypeBase::new_TypeBase_ref(other as *const TypeBase);
        (*this).base.vptr = &raw const Type_VTABLE.0.0.slots as *const rt::Table;
        (*this).parent_ = (*other).parent_;
        set_string::ctor(&raw mut (*this).aliases_);
        (*this).id_ = TypeOracle::FreshTypeId();
        (*this).specialized_from_ = MaybeSpecializationKey::__Cr_new_5e35f();
        (*this).constexpr_version_ = (*(other as *mut Self)).constexpr_version_;
    }

    pub unsafe fn ctor_Kind(
        this: *mut Self,
        kind: TypeBase_Kind,
        parent: *const Self,
        specialized_from: *mut MaybeSpecializationKey,
    ) {
        *(this as *mut TypeBase) = TypeBase::new(kind);

        (*this).base.vptr = &raw const Type_VTABLE.0.0.slots as *const rt::Table;
        (*this).parent_ = parent;
        set_string::ctor(&raw mut (*this).aliases_);

        (*this).id_ = TypeOracle::FreshTypeId();
        MaybeSpecializationKey::ctor_MaybeSpecializationKey_ref(&raw mut (*this).specialized_from_, specialized_from);
        (*this).constexpr_version_ = std::ptr::null::<Self>();
    }

    /// Default rendering for error messages etc.
    pub unsafe fn ToString(ret: *mut basic_string<i8>, this: *const Self) {
        if set_string::__Cr_empty_const_bcfa1(&raw const (*(this as *mut Self)).aliases_) {
            {
                rt::temp!(t_1, basic_string<i8>);
                rt::temp!(t_2, MaybeSpecializationKey);
                rt::ok!(Self::ComputeName(
                    ret,
                    {
                        rt::ok!(((**(this as *const *const Type_vtable)).ToExplicitString)(t_1.p(), this));
                        t_1.live()
                    },
                    {
                        MaybeSpecializationKey::ctor_MaybeSpecializationKey_ref(
                            t_2.p(),
                            Self::GetSpecializedFrom(this),
                        );
                        t_2.live()
                    }
                ));
            }
            return;
        }
        if set_string::__Cr_size_const_35003(&raw const (*(this as *mut Self)).aliases_) == 1 {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                ret,
                __tree_const_iterator_string_3d7e::__Cr_op_deref_const_5e1ef(&set_string::__Cr_begin_23251::<
                    __tree_node_string_void_ptr,
                >(
                    &raw mut (*(this as *mut Self)).aliases_,
                )),
            );
            return;
        }
        rt::local!(result, stringstream);
        stringstream::ctor(result);
        let _result = rt::guard(result);
        let mut i: i32 = 0;
        {
            let mut begin_1: __tree_const_iterator_string_3d7e =
                set_string::__Cr_begin_23251::<__tree_node_string_void_ptr>(&raw mut (*(this as *mut Self)).aliases_);
            let end_1: __tree_const_iterator_string_3d7e =
                set_string::__Cr_end_f4c17::<__tree_node_string_void_ptr>(&raw mut (*(this as *mut Self)).aliases_);
            while __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(begin_1, end_1) {
                let alias: *const basic_string<i8> =
                    __tree_const_iterator_string_3d7e::__Cr_op_deref_const_5e1ef(&raw const begin_1);
                if i == 0 {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            alias,
                        ),
                        c" (aka. ".as_ptr(),
                    );
                } else if i == 1 {
                    op_shl_i8_char_traits_i8_allocator_i8(
                        (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        alias,
                    );
                } else {
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c", ".as_ptr(),
                        ),
                        alias,
                    );
                }
                i = i.wrapping_add(1);
                __tree_const_iterator_string_3d7e::op_inc(&raw mut begin_1);
            }
        }
        op_shl_char_traits_i8_i8_ptr(
            (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c")".as_ptr(),
        );
        stringstream::str__const(ret, result);
    }

    /// This name is not unique, but short and somewhat descriptive.
    /// Used for naming generated code.
    pub unsafe fn SimpleName(ret: *mut basic_string<i8>, this: *const Self) {
        if set_string::__Cr_empty_const_bcfa1(&raw const (*(this as *mut Self)).aliases_) {
            rt::local!(result, stringstream);
            stringstream::ctor(result);
            let _result = rt::guard(result);
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        rt::ok!(((**(this as *const *const Type_vtable)).SimpleNameImpl)(t_1.p(), this));
                        t_1.live()
                    },
                );
            }
            if MaybeSpecializationKey::__Cr_to_bool_const_a5a8d(Self::GetSpecializedFrom(this)) {
                let range_1 =
                    &raw const (*MaybeSpecializationKey::__Cr_op_arrow_const_f305d(Self::GetSpecializedFrom(this)))
                        .specialized_types;
                for t in rt::values(
                    vector_const_Type_ptr::begin_const(range_1).__i_,
                    vector_const_Type_ptr::end_const(range_1).__i_,
                ) {
                    {
                        rt::temp!(t_2, basic_string<i8>);
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                c"_".as_ptr(),
                            ),
                            {
                                rt::ok!(Self::SimpleName(t_2.p(), t));
                                t_2.live()
                            },
                        );
                    }
                }
            }
            stringstream::str__const(ret, result);
            return;
        }
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            ret,
            __tree_const_iterator_string_3d7e::__Cr_op_deref_const_5e1ef(&set_string::__Cr_begin_23251::<
                __tree_node_string_void_ptr,
            >(
                &raw mut (*(this as *mut Self)).aliases_
            )),
        );
    }

    pub unsafe fn GetHandleTypeName(
        ret: *mut basic_string<i8>,
        this: *const Self,
        kind: Type_HandleKind,
        type_name: *const basic_string<i8>,
    ) {
        match kind {
            type_handle_kind::kIndirect => {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        ret,
                        {
                            op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"Handle<".as_ptr(), type_name);
                            t_1.live()
                        },
                        c">".as_ptr(),
                    );
                }
                return;
            }
            type_handle_kind::kDirect => {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        ret,
                        {
                            op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"DirectHandle<".as_ptr(), type_name);
                            t_2.live()
                        },
                        c">".as_ptr(),
                    );
                }
                return;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// TODO(danno): HandlifiedCppTypeName should be used universally in Torque
    /// where the C++ type of a Torque object is required.
    pub unsafe fn HandlifiedCppTypeName(ret: *mut basic_string<i8>, this: *const Self, kind: Type_HandleKind) {
        if ((**(this as *const *const Type_vtable)).IsSubtypeOf)(this, TypeOracle::GetSmiType()) {
            <basic_string<i8>>::ctor_0(ret, c"int".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if ((**(this as *const *const Type_vtable)).IsSubtypeOf)(this, TypeOracle::GetTaggedType()) {
            {
                rt::temp!(t_1, basic_string<i8>);
                Self::GetHandleTypeName(ret, this, kind, {
                    ((**(this as *const *const Type_vtable)).GetConstexprGeneratedTypeName)(t_1.p(), this);
                    t_1.live()
                });
            }
        } else {
            ((**(this as *const *const Type_vtable)).GetConstexprGeneratedTypeName)(ret, this);
        }
    }

    pub unsafe fn TagglifiedCppTypeName(ret: *mut basic_string<i8>, this: *const Self) {
        if ((**(this as *const *const Type_vtable)).IsSubtypeOf)(this, rt::ok!(TypeOracle::GetSmiType())) {
            <basic_string<i8>>::ctor_0(ret, c"int".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if ((**(this as *const *const Type_vtable)).IsSubtypeOf)(this, rt::ok!(TypeOracle::GetTaggedType())) {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    ret,
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Tagged<".as_ptr(), {
                            rt::ok!(((**(this as *const *const Type_vtable)).GetConstexprGeneratedTypeName)(
                                t_2.p(),
                                this
                            ));
                            t_2.live()
                        });
                        t_1.live()
                    },
                    c">".as_ptr(),
                );
            }
        } else {
            rt::ok!(((**(this as *const *const Type_vtable)).GetConstexprGeneratedTypeName)(ret, this));
        }
    }

    pub unsafe fn IsSubtypeOf(this: *const Self, supertype: *const Self) -> bool {
        if TypeBase::IsTopType(supertype as *const TypeBase) {
            return true;
        }
        if Self::IsNever(this) {
            return true;
        }
        let union_type: *const UnionType = UnionType::DynamicCast(supertype as *const TypeBase);
        if !union_type.is_null() {
            return UnionType::IsSupertypeOf(union_type, this);
        }
        let mut subtype = this;
        while !subtype.is_null() {
            if subtype == supertype {
                return true;
            }
            subtype = Self::parent(subtype);
        }
        false
    }

    pub unsafe fn GetConstexprGeneratedTypeName(ret: *mut basic_string<i8>, this: *const Self) {
        let constexpr_version: *const Self = ((**(this as *const *const Type_vtable)).ConstexprVersion)(this);
        if constexpr_version.is_null() {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, MessageBuilder);
                torque_Error_i8_array_ref_string_ref_i8_array_ref_80_a32d1::<7, 38>(
                    t_1.p(),
                    rt::literal(b"Type '\0"),
                    {
                        rt::ok!(Self::ToString(t_2.p(), this));
                        t_2.live()
                    },
                    rt::literal(b"' requires a constexpr representation\0"),
                );
                t_1.live();
            }
            <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        rt::ok!(Self::GetGeneratedTypeName(ret, constexpr_version));
    }

    pub unsafe fn ClassSupertype(this: *const Self) -> __Cr_optional_15d95<*const ClassType> {
        let mut t = this;
        while !t.is_null() {
            let class_type: *const ClassType = ClassType::torque_DynamicCast_TypeBase_ptr_1698a(t as *const TypeBase);
            if !class_type.is_null() {
                return __Cr_optional_15d95::<*const ClassType>::__Cr_new_T_389_124fd(class_type);
            }
            t = Self::parent(t);
        }
        __Cr_optional_15d95::<*const ClassType>::__Cr_new_nullopt_t_f9edb(nullopt)
    }

    pub unsafe fn StructSupertype(this: *const Self) -> __Cr_optional_15d95<*const StructType> {
        let mut t = this;
        while !t.is_null() {
            let struct_type: *const StructType =
                StructType::torque_DynamicCast_TypeBase_ptr_9dac5(t as *const TypeBase);
            if !struct_type.is_null() {
                return __Cr_optional_15d95::<*const StructType>::__Cr_new_T_389_124fd(struct_type);
            }
            t = Self::parent(t);
        }
        __Cr_optional_15d95::<*const StructType>::__Cr_new_nullopt_t_f9edb(nullopt)
    }

    pub unsafe fn AggregateSupertype(this: *const Self) -> __Cr_optional_15d95<*const AggregateType> {
        let mut t = this;
        while !t.is_null() {
            let aggregate_type: *const AggregateType = AggregateType::DynamicCast(t as *const TypeBase);
            if !aggregate_type.is_null() {
                return __Cr_optional_15d95::<*const AggregateType>::__Cr_new_T_389_124fd(aggregate_type);
            }
            t = Self::parent(t);
        }
        __Cr_optional_15d95::<*const AggregateType>::__Cr_new_nullopt_t_f9edb(nullopt)
    }

    pub unsafe fn CommonSupertype(a: *const Self, b: *const Self) -> *const Self {
        let mut diff: i32 = Self::Depth(a).wrapping_sub(Self::Depth(b));
        let mut a_supertype = a;
        let mut b_supertype = b;
        while diff > 0 {
            a_supertype = Self::parent(a_supertype);
            diff -= 1;
        }
        while diff < 0 {
            b_supertype = Self::parent(b_supertype);
            diff += 1;
        }
        while !a_supertype.is_null() && !b_supertype.is_null() {
            if a_supertype == b_supertype {
                return a_supertype;
            }
            a_supertype = Self::parent(a_supertype);
            b_supertype = Self::parent(b_supertype);
        }
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            {
                ReportError_string({
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_3.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_3740(t_4.p(), c"types ".as_ptr(), {
                                                rt::ok!(Self::ToString(t_5.p(), a));
                                                t_5.live()
                                            });
                                            t_4.live()
                                        },
                                        c" and ".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                {
                                    rt::ok!(Self::ToString(t_6.p(), b));
                                    t_6.live()
                                },
                            );
                            t_2.live()
                        },
                        c" have no common supertype".as_ptr(),
                    );
                    t_1.live()
                });
                return rt::nothing();
            }
        }
    }

    pub unsafe fn Depth(this: *const Self) -> i32 {
        let mut result: i32 = 0;
        let mut current = (*this).parent_;
        while !current.is_null() {
            result = result.wrapping_add(1);
            current = (*current).parent_;
        }
        result
    }

    pub unsafe fn IsAbstractName(this: *const Self, name: *const basic_string<i8>) -> bool {
        if !TypeBase::IsAbstractType(this as *const TypeBase) {
            return false;
        }
        op_eq_i8_char_traits_i8_allocator_i8_string_ref(
            AbstractType::name(AbstractType::cast(this as *const TypeBase)),
            name,
        )
    }

    pub unsafe fn GetGeneratedTypeName(ret: *mut basic_string<i8>, this: *const Self) {
        rt::ok!(((**(this as *const *const Type_vtable)).GetGeneratedTypeNameImpl)(ret, this));
        let _result = rt::guard(ret);
        if <basic_string<i8>>::__Cr_empty_const_672c8(ret)
            || op_eq_i8_char_traits_i8_allocator_i8(ret, c"TNode<>".as_ptr())
        {
            {
                rt::temp!(t_1, basic_string<i8>);
                {
                    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_95_18edb::<38, 41>(
                        rt::literal(b"Generated type is required for type '\0"),
                        {
                            rt::ok!(Self::ToString(t_1.p(), this));
                            t_1.live()
                        },
                        rt::literal(b"'. Use 'generates' clause in definition.\0"),
                    );
                    return rt::nothing();
                }
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn GetGeneratedTNodeTypeName(ret: *mut basic_string<i8>, this: *const Self) {
        rt::ok!(((**(this as *const *const Type_vtable)).GetGeneratedTNodeTypeNameImpl)(ret, this));
        let _result = rt::guard(ret);
        if <basic_string<i8>>::__Cr_empty_const_672c8(ret)
            || ((**(this as *const *const Type_vtable)).IsConstexpr)(this)
        {
            {
                rt::temp!(t_1, basic_string<i8>);
                {
                    torque_ReportError_i8_array_ref_string_ref_i8_array_ref_95_18edb::<44, 41>(
                        rt::literal(b"Generated TNode type is required for type '\0"),
                        {
                            rt::ok!(Self::ToString(t_1.p(), this));
                            t_1.live()
                        },
                        rt::literal(b"'. Use 'generates' clause in definition.\0"),
                    );
                    return rt::nothing();
                }
            }
        }
        core::mem::forget(_result);
    }
}

impl AbstractType {
    pub unsafe fn GetGeneratedTypeNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        // A special case that is not very well represented by the "generates"
        // syntax in the .tq files: Lazy<T> represents a std::function that
        // produces a TNode of the wrapped type.
        let mut type_wrapped_in_lazy: __Cr_optional_15d95<*const Type> =
            Type::MatchUnaryGeneric(this as *const Type, rt::ok!(TypeOracle::GetLazyGeneric()));
        if type_wrapped_in_lazy.__Cr_to_bool_const_b2e93() {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    ret,
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"std::function<".as_ptr(), {
                            rt::ok!(Type::GetGeneratedTypeName(
                                t_2.p(),
                                *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_67575(&raw mut type_wrapped_in_lazy)
                            ));
                            t_2.live()
                        });
                        t_1.live()
                    },
                    c"()>".as_ptr(),
                );
            }
            return;
        }
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).generated_type_) {
            rt::ok!(Type::GetGeneratedTypeName(ret, Type::parent(this as *const Type)));
            return;
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            if Self::IsConstexpr(this) {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).generated_type_);
            } else {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    ret,
                    {
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_3.p(),
                            c"TNode<".as_ptr(),
                            &raw const (*this).generated_type_,
                        );
                        t_3.live()
                    },
                    c">".as_ptr(),
                );
            }
        }
    }

    pub unsafe fn GetGeneratedTNodeTypeNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).generated_type_) {
            rt::ok!(Type::GetGeneratedTNodeTypeName(ret, Type::parent(this as *const Type)));
            return;
        }
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).generated_type_);
    }

    pub unsafe fn GetTypeCheckers(ret: *mut vector_TypeChecker, this: *const Self) {
        if Self::UseParentTypeChecker(this) {
            let this_1 = Type::parent(this as *const Type);
            ((**(this_1 as *const *const Type_vtable)).GetTypeCheckers)(ret, this_1);
            return;
        }
        rt::local!(type_name, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(type_name, Self::name(this));
        let _type_name = rt::guard(type_name);
        let mut strong_type: __Cr_optional_15d95<*const Type> =
            Type::MatchUnaryGeneric(this as *const Type, TypeOracle::GetWeakGeneric());
        if strong_type.__Cr_to_bool_const_b2e93() {
            let mut strong_runtime_types = rt::room!(vector_TypeChecker);
            let this_2 = *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_67575(&raw mut strong_type);
            ((**(this_2 as *const *const Type_vtable)).GetTypeCheckers)(&raw mut strong_runtime_types, this_2);
            let _strong_runtime_types = rt::guard(&raw mut strong_runtime_types);
            *ret = vector_TypeChecker::new();
            let _result = rt::guard(ret);
            for type_ in rt::each(
                vector_TypeChecker::begin(&raw mut strong_runtime_types).__i_,
                vector_TypeChecker::end(&raw mut strong_runtime_types).__i_,
            ) {
                // Generic parameter in Weak<T> should have already been checked to
                // extend HeapObject, so it couldn't itself be another weak type.
                {
                    rt::temp!(t_3, TypeChecker);
                    vector_TypeChecker::push_back_TypeChecker_ref(ret, {
                        {
                            let v_4 = t_3.p();
                            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).type_, type_name);

                            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                                &raw mut (*v_4).weak_ref_to,
                                &raw const (*type_).type_,
                            );
                        }
                        t_3.live()
                    });
                }
            }
            core::mem::forget(_result);
            return;
        }
        {
            rt::temp!(t_5, [TypeChecker; 1]);
            vector_TypeChecker::ctor_initializer_list_TypeChecker(
                ret,
                initializer_list::<TypeChecker> {
                    __begin_: {
                        let a_6 = t_5.p() as *mut TypeChecker;
                        {
                            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*a_6).type_, type_name);

                            <basic_string<i8>>::ctor_0(
                                &raw mut (*a_6).weak_ref_to,
                                rt::EMPTY.as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                        }
                        t_5.live()
                    } as *const TypeChecker,
                    __size_: 1,
                },
            );
        }
    }
}

impl BuiltinPointerType {
    pub unsafe fn ToExplicitString(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(result, stringstream);
        stringstream::ctor(result);
        let _result = rt::guard(result);
        op_shl_char_traits_i8_i8_ptr(
            (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"builtin (".as_ptr(),
        );
        rt::ok!(PrintCommaSeparatedList_vector_const_Type_ptr(
            (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            &raw const (*this).parameter_types_
        ));
        rt::ok!(op_shl(
            op_shl_char_traits_i8_i8_ptr(
                (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c") => ".as_ptr()
            ),
            (*this).return_type_
        ));
        stringstream::str__const(ret, result);
    }

    pub unsafe fn SimpleNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(result, stringstream);
        stringstream::ctor(result);
        let _result = rt::guard(result);
        op_shl_char_traits_i8_i8_ptr(
            (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"BuiltinPointer".as_ptr(),
        );
        {
            for t in rt::values(
                vector_const_Type_ptr::begin_const(&raw const (*this).parameter_types_).__i_,
                vector_const_Type_ptr::end_const(&raw const (*this).parameter_types_).__i_,
            ) {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c"_".as_ptr(),
                        ),
                        {
                            rt::ok!(Type::SimpleName(t_1.p(), t));
                            t_1.live()
                        },
                    );
                }
            }
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"_".as_ptr(),
                ),
                {
                    rt::ok!(Type::SimpleName(t_2.p(), (*this).return_type_));
                    t_2.live()
                },
            );
        }
        stringstream::str__const(ret, result);
    }
}

impl UnionType {
    pub unsafe fn ToExplicitString(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(result, stringstream);
        stringstream::ctor(result);
        let _result = rt::guard(result);
        op_shl_char_traits_i8_i8_ptr(
            (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"(".as_ptr(),
        );
        let mut first = true;
        {
            let mut begin_1: __tree_const_iterator_const_Type_ptr_01d5 =
                set_const_Type_ptr_TypeLess::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*const Type, *const Type>>(
                    &raw const (*this).types_,
                );
            let end_1: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_end_const_3a711::<
                __Cr___tree_node_c55ed<*const Type, *const Type>,
            >(&raw const (*this).types_);
            while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(begin_1, end_1)
            {
                let t = *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const begin_1);
                if !first {
                    op_shl_char_traits_i8_i8_ptr(
                        (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c" | ".as_ptr(),
                    );
                }
                first = false;
                rt::ok!(op_shl((result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, t));
                __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut begin_1);
            }
        }
        op_shl_char_traits_i8_i8_ptr(
            (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c")".as_ptr(),
        );
        stringstream::str__const(ret, result);
    }

    pub unsafe fn SimpleNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(result, stringstream);
        stringstream::ctor(result);
        let _result = rt::guard(result);
        let mut first = true;
        let mut begin_1: __tree_const_iterator_const_Type_ptr_01d5 =
            set_const_Type_ptr_TypeLess::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*const Type, *const Type>>(
                &raw const (*this).types_,
            );
        let end_1: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_end_const_3a711::<
            __Cr___tree_node_c55ed<*const Type, *const Type>,
        >(&raw const (*this).types_);
        while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(begin_1, end_1) {
            let t = *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            if !first {
                op_shl_char_traits_i8_i8_ptr(
                    (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"_OR_".as_ptr(),
                );
            }
            first = false;
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        rt::ok!(Type::SimpleName(t_1.p(), t));
                        t_1.live()
                    },
                );
            }
            __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut begin_1);
        }
        stringstream::str__const(ret, result);
    }

    pub unsafe fn InsertGeneratedTNodeTypeName(names: *mut set_string, t: *const Type) {
        if TypeBase::IsUnionType(t as *const TypeBase) {
            let range_1 = &raw const (*(t as *const Self)).types_;
            let mut begin_1: __tree_const_iterator_const_Type_ptr_01d5 =
                set_const_Type_ptr_TypeLess::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*const Type, *const Type>>(
                    range_1,
                );
            let end_1: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_end_const_3a711::<
                __Cr___tree_node_c55ed<*const Type, *const Type>,
            >(range_1);
            while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(begin_1, end_1)
            {
                let u = *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const begin_1);
                {
                    rt::temp!(t_1, basic_string<i8>);
                    set_string::__Cr_insert_string_ref_7deed(names, {
                        rt::ok!(Type::GetGeneratedTNodeTypeName(t_1.p(), u));
                        t_1.live()
                    });
                }
                __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut begin_1);
            }
        } else {
            {
                rt::temp!(t_2, basic_string<i8>);
                set_string::__Cr_insert_string_ref_7deed(names, {
                    rt::ok!(Type::GetGeneratedTNodeTypeName(t_2.p(), t));
                    t_2.live()
                });
            }
        }
    }

    pub unsafe fn GetGeneratedTNodeTypeNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        // For non-tagged unions, use the parent GetGeneratedTNodeTypeName.
        let mut begin_1: __tree_const_iterator_const_Type_ptr_01d5 =
            set_const_Type_ptr_TypeLess::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*const Type, *const Type>>(
                &raw const (*this).types_,
            );
        let end_1: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_end_const_3a711::<
            __Cr___tree_node_c55ed<*const Type, *const Type>,
        >(&raw const (*this).types_);
        while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(begin_1, end_1) {
            let t = *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            if !((**(t as *const *const Type_vtable)).IsSubtypeOf)(t, rt::ok!(TypeOracle::GetTaggedType())) {
                rt::ok!(Type::GetGeneratedTNodeTypeName(ret, Type::parent(this as *const Type)));
                return;
            }
            __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut begin_1);
        }
        rt::local!(simple_name, basic_string<i8>);
        rt::ok!(Type::SimpleName(simple_name, this as *const Type));
        let _simple_name = rt::guard(simple_name);
        if op_eq_i8_char_traits_i8_allocator_i8(simple_name, c"Object".as_ptr()) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, simple_name);
            return;
        }
        if op_eq_i8_char_traits_i8_allocator_i8(simple_name, c"Number".as_ptr()) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, simple_name);
            return;
        }
        if op_eq_i8_char_traits_i8_allocator_i8(simple_name, c"Numeric".as_ptr()) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, simple_name);
            return;
        }
        if op_eq_i8_char_traits_i8_allocator_i8(simple_name, c"JSAny".as_ptr()) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, simple_name);
            return;
        }
        if op_eq_i8_char_traits_i8_allocator_i8(simple_name, c"JSPrimitive".as_ptr()) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, simple_name);
            return;
        }
        rt::local!(names, set_string);
        set_string::ctor(names);
        let _names = rt::guard(names);
        let mut begin_2: __tree_const_iterator_const_Type_ptr_01d5 =
            set_const_Type_ptr_TypeLess::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*const Type, *const Type>>(
                &raw const (*this).types_,
            );
        let end_2: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_end_const_3a711::<
            __Cr___tree_node_c55ed<*const Type, *const Type>,
        >(&raw const (*this).types_);
        while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(begin_2, end_2) {
            let t = *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const begin_2);
            rt::ok!(Self::InsertGeneratedTNodeTypeName(names, t));
            __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut begin_2);
        }
        rt::local!(result, stringstream);
        stringstream::ctor(result);
        let _result = rt::guard(result);
        op_shl_char_traits_i8_i8_ptr(
            (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"Union<".as_ptr(),
        );
        let mut first = true;
        {
            let mut begin_3: __tree_const_iterator_string_3d7e =
                set_string::__Cr_begin_23251::<__tree_node_string_void_ptr>(names);
            let end_3: __tree_const_iterator_string_3d7e =
                set_string::__Cr_end_f4c17::<__tree_node_string_void_ptr>(names);
            while __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(begin_3, end_3) {
                let name: *const basic_string<i8> =
                    __tree_const_iterator_string_3d7e::__Cr_op_deref_const_5e1ef(&raw const begin_3);
                if !first {
                    op_shl_char_traits_i8_i8_ptr(
                        (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c", ".as_ptr(),
                    );
                }
                first = false;
                op_shl_i8_char_traits_i8_allocator_i8(
                    (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    name,
                );
                __tree_const_iterator_string_3d7e::op_inc(&raw mut begin_3);
            }
        }
        op_shl_char_traits_i8_i8_ptr(
            (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c">".as_ptr(),
        );
        stringstream::str__const(ret, result);
    }

    pub unsafe fn GetRuntimeType(ret: *mut basic_string<i8>, this: *const Self) {
        let mut begin_1: __tree_const_iterator_const_Type_ptr_01d5 =
            set_const_Type_ptr_TypeLess::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*const Type, *const Type>>(
                &raw const (*this).types_,
            );
        let end_1: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_end_const_3a711::<
            __Cr___tree_node_c55ed<*const Type, *const Type>,
        >(&raw const (*this).types_);
        while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(begin_1, end_1) {
            let t = *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            if !((**(t as *const *const Type_vtable)).IsSubtypeOf)(t, rt::ok!(TypeOracle::GetTaggedType())) {
                let this_1 = Type::parent(this as *const Type);
                rt::ok!(((**(this_1 as *const *const Type_vtable)).GetRuntimeType)(ret, this_1));
                return;
            }
            __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut begin_1);
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"Tagged<".as_ptr(), {
                        rt::ok!(Self::GetConstexprGeneratedTypeName(t_3.p(), this));
                        t_3.live()
                    });
                    t_2.live()
                },
                c">".as_ptr(),
            );
        }
    }

    pub unsafe fn InsertConstexprGeneratedTypeName(names: *mut set_string, t: *const Type) {
        if TypeBase::IsUnionType(t as *const TypeBase) {
            let range_1 = &raw const (*(t as *const Self)).types_;
            let mut begin_1: __tree_const_iterator_const_Type_ptr_01d5 =
                set_const_Type_ptr_TypeLess::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*const Type, *const Type>>(
                    range_1,
                );
            let end_1: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_end_const_3a711::<
                __Cr___tree_node_c55ed<*const Type, *const Type>,
            >(range_1);
            while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(begin_1, end_1)
            {
                let u = *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const begin_1);
                {
                    rt::temp!(t_1, basic_string<i8>);
                    set_string::__Cr_insert_string_ref_7deed(names, {
                        rt::ok!(((**(u as *const *const Type_vtable)).GetConstexprGeneratedTypeName)(t_1.p(), u));
                        t_1.live()
                    });
                }
                __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut begin_1);
            }
        } else {
            {
                rt::temp!(t_2, basic_string<i8>);
                set_string::__Cr_insert_string_ref_7deed(names, {
                    rt::ok!(((**(t as *const *const Type_vtable)).GetConstexprGeneratedTypeName)(t_2.p(), t));
                    t_2.live()
                });
            }
        }
    }

    pub unsafe fn GetConstexprGeneratedTypeName(ret: *mut basic_string<i8>, this: *const Self) {
        // For non-tagged unions, use the superclass GetConstexprGeneratedTypeName.
        let mut begin_1: __tree_const_iterator_const_Type_ptr_01d5 =
            set_const_Type_ptr_TypeLess::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*const Type, *const Type>>(
                &raw const (*this).types_,
            );
        let end_1: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_end_const_3a711::<
            __Cr___tree_node_c55ed<*const Type, *const Type>,
        >(&raw const (*this).types_);
        while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(begin_1, end_1) {
            let t = *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            if !((**(t as *const *const Type_vtable)).IsSubtypeOf)(t, rt::ok!(TypeOracle::GetTaggedType())) {
                rt::ok!(Type::GetConstexprGeneratedTypeName(ret, this as *const Type));
                return;
            }
            __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut begin_1);
        }
        // Allow some aliased simple names to be used as-is.
        rt::local!(simple_name, basic_string<i8>);
        rt::ok!(Type::SimpleName(simple_name, this as *const Type));
        let _simple_name = rt::guard(simple_name);
        if op_eq_i8_char_traits_i8_allocator_i8(simple_name, c"Object".as_ptr()) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, simple_name);
            return;
        }
        if op_eq_i8_char_traits_i8_allocator_i8(simple_name, c"Number".as_ptr()) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, simple_name);
            return;
        }
        if op_eq_i8_char_traits_i8_allocator_i8(simple_name, c"Numeric".as_ptr()) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, simple_name);
            return;
        }
        if op_eq_i8_char_traits_i8_allocator_i8(simple_name, c"JSAny".as_ptr()) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, simple_name);
            return;
        }
        if op_eq_i8_char_traits_i8_allocator_i8(simple_name, c"JSPrimitive".as_ptr()) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, simple_name);
            return;
        }
        // Deduplicate generated typenames and flatten unions.
        rt::local!(names, set_string);
        set_string::ctor(names);
        let _names = rt::guard(names);
        let mut begin_2: __tree_const_iterator_const_Type_ptr_01d5 =
            set_const_Type_ptr_TypeLess::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*const Type, *const Type>>(
                &raw const (*this).types_,
            );
        let end_2: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_end_const_3a711::<
            __Cr___tree_node_c55ed<*const Type, *const Type>,
        >(&raw const (*this).types_);
        while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(begin_2, end_2) {
            let t = *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const begin_2);
            rt::ok!(Self::InsertConstexprGeneratedTypeName(names, t));
            __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut begin_2);
        }
        rt::local!(result, stringstream);
        stringstream::ctor(result);
        let _result = rt::guard(result);
        op_shl_char_traits_i8_i8_ptr(
            (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"Union<".as_ptr(),
        );
        let mut first = true;
        {
            let mut begin_3: __tree_const_iterator_string_3d7e =
                set_string::__Cr_begin_23251::<__tree_node_string_void_ptr>(names);
            let end_3: __tree_const_iterator_string_3d7e =
                set_string::__Cr_end_f4c17::<__tree_node_string_void_ptr>(names);
            while __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(begin_3, end_3) {
                let name: *const basic_string<i8> =
                    __tree_const_iterator_string_3d7e::__Cr_op_deref_const_5e1ef(&raw const begin_3);
                if !first {
                    op_shl_char_traits_i8_i8_ptr(
                        (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c", ".as_ptr(),
                    );
                }
                first = false;
                op_shl_i8_char_traits_i8_allocator_i8(
                    (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    name,
                );
                __tree_const_iterator_string_3d7e::op_inc(&raw mut begin_3);
            }
        }
        op_shl_char_traits_i8_i8_ptr(
            (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c">".as_ptr(),
        );
        stringstream::str__const(ret, result);
    }

    pub unsafe fn GetDebugType(ret: *mut basic_string<i8>, this: *const Self) {
        let this_1 = Type::parent(this as *const Type);
        rt::ok!(((**(this_1 as *const *const Type_vtable)).GetDebugType)(ret, this_1));
    }

    pub unsafe fn RecomputeParent(this: *mut Self) {
        let mut parent: *const Type = std::ptr::null::<Type>();
        let mut begin_1: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_begin_23251::<
            __Cr___tree_node_c55ed<*const Type, *const Type>,
        >(&raw mut (*this).types_);
        let end_1: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_end_f4c17::<
            __Cr___tree_node_c55ed<*const Type, *const Type>,
        >(&raw mut (*this).types_);
        while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(begin_1, end_1) {
            let t = *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            if parent.is_null() {
                parent = t;
            } else {
                parent = rt::ok!(Type::CommonSupertype(parent, t));
            }
            __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut begin_1);
        }
        Type::set_parent(this as *mut Type, parent);
    }

    pub unsafe fn Subtract(this: *mut Self, t: *const Type) {
        let mut it: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_begin_23251::<
            __Cr___tree_node_c55ed<*const Type, *const Type>,
        >(&raw mut (*this).types_);
        while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(
            it,
            set_const_Type_ptr_TypeLess::__Cr_end_f4c17::<__Cr___tree_node_c55ed<*const Type, *const Type>>(
                &raw mut (*this).types_,
            ),
        ) {
            let this_1 = *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const it);
            if ((**(this_1 as *const *const Type_vtable)).IsSubtypeOf)(this_1, t) {
                it = set_const_Type_ptr_TypeLess::erase___tree_const_iterator_const_Type_ptr_01d5(
                    &raw mut (*this).types_,
                    it,
                );
            } else {
                __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut it);
            }
        }
        if set_const_Type_ptr_TypeLess::__Cr_empty_const_bcfa1(&raw const (*this).types_) {
            set_const_Type_ptr_TypeLess::__Cr_insert_Type_ptr_ref_d455c(
                &raw mut (*this).types_,
                &mut rt::ok!(TypeOracle::GetNeverType()),
            );
        }
        rt::ok!(Self::RecomputeParent(this));
    }
}

pub unsafe fn SubtractType(a: *const Type, b: *const Type) -> *const Type {
    let mut result = rt::room!(UnionType);
    UnionType::FromType(&raw mut result, a);
    let _result = rt::guard(&raw mut result);
    rt::ok!(UnionType::Subtract(&raw mut result, b));
    {
        rt::temp!(t_1, UnionType);
        TypeOracle::GetUnionType({
            UnionType::torque_ctor_UnionType_ref_076ce(t_1.p(), &raw const result);
            t_1.live()
        })
    }
}

impl BitFieldStructType {
    pub unsafe fn ToExplicitString(ret: *mut basic_string<i8>, this: *const Self) {
        op_add_i8_char_traits_i8_allocator_i8(ret, c"bitfield struct ".as_ptr(), Self::name(this));
    }

    pub unsafe fn LookupField(this: *const Self, name: *const basic_string<i8>) -> *const BitField {
        for field in rt::each(
            vector_BitField::begin_const(&raw const (*this).fields_).__i_,
            vector_BitField::end_const(&raw const (*this).fields_).__i_,
        ) {
            if op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const (*field).name_and_type.name, name) {
                return field;
            }
        }
        {
            torque_ReportError_i8_array_ref_string_ref_95_63f03::<24>(rt::literal(b"Couldn't find bitfield \0"), name);
            return rt::nothing();
        }
    }
}

impl AggregateType {
    pub unsafe fn CheckForDuplicateFields(this: *const Self) {
        // Check the aggregate hierarchy and currently defined class for duplicate
        // field declarations.
        rt::local!(hierarchy, vector_const_AggregateType_ptr);
        rt::ok!(Self::GetHierarchy(hierarchy, this));
        let _hierarchy = rt::guard(hierarchy);
        rt::local!(field_names, map_string_const_AggregateType_ptr);
        map_string_const_AggregateType_ptr::ctor(field_names);
        let _field_names = rt::guard(field_names);
        for aggregate_type in rt::values(
            vector_const_AggregateType_ptr::begin(hierarchy).__i_,
            vector_const_AggregateType_ptr::end(hierarchy).__i_,
        ) {
            let range_2: *const vector_Field = rt::ok!(Self::fields(aggregate_type));
            for field in rt::each(vector_Field::begin_const(range_2).__i_, vector_Field::end_const(range_2).__i_) {
                let field_name = &raw const (*field).name_and_type.name;
                let i: __map_iterator<__tree_iterator_346a> =
                    map_string_const_AggregateType_ptr::__Cr_find_string_ref_4eedd(field_names, field_name);
                if __Cr_op_ne_T_T_c0603::<
                    basic_string<i8>,
                    *const Self,
                    __Cr___tree_node_c55ed<__value_type_string_const_AggregateType_ptr, pair_const_string_61c3>,
                >(
                    i,
                    map_string_const_AggregateType_ptr::end::<
                        __Cr___tree_node_c55ed<__value_type_string_const_AggregateType_ptr, pair_const_string_61c3>,
                    >(field_names),
                ) {
                    rt::local!(current_source_position, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
                    ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_SourcePosition_ref_39(current_source_position, &raw const (*field).pos);
                    let _current_source_position = rt::guard(current_source_position);
                    rt::local!(aggregate_type_name, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        aggregate_type_name,
                        if TypeBase::IsClassType(aggregate_type as *const TypeBase) {
                            c"class".as_ptr()
                        } else {
                            c"struct".as_ptr()
                        },
                        rt::zeroed!(allocator<i8>),
                    );
                    let _aggregate_type_name = rt::guard(aggregate_type_name);
                    if (*__map_iterator::<__tree_iterator_346a>::__Cr_op_arrow_const_f7497(&raw const i)).second == this
                    {
                        {
                            ReportError_string_ref_5b24(
                                aggregate_type_name,
                                rt::literal(b" '\0"),
                                Self::name(this),
                                rt::literal(b"' declares a field with the name '\0"),
                                field_name,
                                rt::literal(b"' more than once\0"),
                            );
                            return rt::nothing();
                        };
                    } else {
                        {
                            ReportError_string_ref_96b2(
                                aggregate_type_name,
                                rt::literal(b" '\0"),
                                Self::name(this),
                                rt::literal(b"' declares a field with the name '\0"),
                                field_name,
                                rt::literal(b"' that masks an inherited field from class '\0"),
                                Self::name(
                                    (*__map_iterator::<__tree_iterator_346a>::__Cr_op_arrow_const_f7497(&raw const i))
                                        .second,
                                ),
                                rt::literal(b"'\0"),
                            );
                            return rt::nothing();
                        };
                    }
                }
                *map_string_const_AggregateType_ptr::__Cr_op_index_string_ref_3ed8d(field_names, field_name) =
                    aggregate_type;
            }
        }
    }

    pub unsafe fn GetHierarchy(ret: *mut vector_const_AggregateType_ptr, this: *const Self) {
        if !(*(this as *mut Self)).is_finalized_ {
            rt::ok!(((**(this as *const *const AggregateType_vtable)).Finalize)(this));
        }
        *ret = vector_const_AggregateType_ptr::new();
        let _hierarchy = rt::guard(ret);
        let mut current_container_type = this;
        while !current_container_type.is_null() {
            vector_const_AggregateType_ptr::__Cr_push_back_T_dbd19(ret, current_container_type);
            current_container_type = if TypeBase::IsClassType(current_container_type as *const TypeBase) {
                ClassType::GetSuperClass(ClassType::cast(current_container_type as *const TypeBase))
            } else {
                std::ptr::null::<ClassType>()
            } as *const Self;
        }
        __Cr_reverse_T_T_54_dcdc1::<Self>(
            vector_const_AggregateType_ptr::begin(ret),
            vector_const_AggregateType_ptr::end(ret),
        );
        core::mem::forget(_hierarchy);
    }

    pub unsafe fn HasField(this: *const Self, name: *const basic_string<i8>) -> bool {
        if !(*(this as *mut Self)).is_finalized_ {
            rt::ok!(((**(this as *const *const AggregateType_vtable)).Finalize)(this));
        }
        for field in rt::each(
            vector_Field::begin_const(&raw const (*this).fields_).__i_,
            vector_Field::end_const(&raw const (*this).fields_).__i_,
        ) {
            if op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const (*field).name_and_type.name, name) {
                return true;
            }
        }
        if !Type::parent(this as *const Type).is_null() {
            let parent_class: *const ClassType =
                ClassType::torque_DynamicCast_TypeBase_ptr_1698a(Type::parent(this as *const Type) as *const TypeBase);
            if !parent_class.is_null() {
                return rt::ok!(Self::HasField(parent_class as *const Self, name));
            }
        }
        false
    }

    /// Use this lookup if you do not want to trigger finalization on this type.
    pub unsafe fn LookupFieldInternal(this: *const Self, name: *const basic_string<i8>) -> *const Field {
        for field in rt::each(
            vector_Field::begin_const(&raw const (*this).fields_).__i_,
            vector_Field::end_const(&raw const (*this).fields_).__i_,
        ) {
            if op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const (*field).name_and_type.name, name) {
                return field;
            }
        }
        if !Type::parent(this as *const Type).is_null() {
            let parent_class: *const ClassType =
                ClassType::torque_DynamicCast_TypeBase_ptr_1698a(Type::parent(this as *const Type) as *const TypeBase);
            if !parent_class.is_null() {
                return rt::ok!(Self::LookupField(parent_class as *const Self, name));
            }
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            {
                torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_21e9d::<10, 11>(
                    rt::literal(b"no field \0"),
                    name,
                    rt::literal(b" found in \0"),
                    {
                        rt::ok!(Type::ToString(t_1.p(), this as *const Type));
                        t_1.live()
                    },
                );
                return rt::nothing();
            }
        }
    }

    pub unsafe fn LookupField(this: *const Self, name: *const basic_string<i8>) -> *const Field {
        if !(*(this as *mut Self)).is_finalized_ {
            rt::ok!(((**(this as *const *const AggregateType_vtable)).Finalize)(this));
        }
        rt::ok!(Self::LookupFieldInternal(this, name))
    }
}

impl StructType {
    pub unsafe fn ctor(
        this: *mut Self,
        nspace: *mut Namespace,
        decl: *const StructDeclaration,
        specialized_from: *mut MaybeSpecializationKey,
    ) {
        {
            rt::temp!(t_1, MaybeSpecializationKey);
            AggregateType::ctor(
                this as *mut AggregateType,
                type_base_kind::kStructType,
                std::ptr::null::<Type>(),
                nspace,
                &raw const (*(*decl).base.name).value,
                {
                    MaybeSpecializationKey::ctor_MaybeSpecializationKey_ref(t_1.p(), specialized_from);
                    t_1.live()
                },
            );
        }
        let _part = rt::part(this as *mut AggregateType);
        *(this as *mut *const rt::Table) = &raw const StructType_VTABLE.0.0.slots as *const rt::Table;
        (*this).decl_ = decl;
        <basic_string<i8>>::ctor(&raw mut (*this).generated_type_name_);
        let _part_2 = rt::part(&raw mut (*this).generated_type_name_);
        if base_op_and_T_T_10d27((*decl).flags, struct_flag::kExport).to_i32() != 0 {
            {
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).generated_type_name_, {
                    op_add_i8_char_traits_i8_allocator_i8(
                        t_2.p(),
                        c"TorqueStruct".as_ptr(),
                        AggregateType::name(this as *const AggregateType),
                    );
                    t_2.live()
                });
            }
        } else {
            {
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).generated_type_name_, {
                    GlobalContext::MakeUniqueName(t_3.p(), {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_4.p(), c"TorqueStruct".as_ptr(), {
                            rt::ok!(Type::SimpleName(t_5.p(), this as *const Type));
                            t_5.live()
                        });
                        t_4.live()
                    });
                    t_3.live()
                });
            }
        }
    }

    pub unsafe fn GetGeneratedTypeNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).generated_type_name_);
    }

    /// Returns the sum of the size of all members.
    pub unsafe fn PackedSize(this: *const Self) -> usize {
        let mut result: usize = 0;
        let range_1: *const vector_Field = rt::ok!(AggregateType::fields(this as *const AggregateType));
        for field in rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_) {
            {
                rt::temp!(t_1, tuple_usize_string);
                result = result.wrapping_add(*get_0_usize_string_1102({
                    rt::ok!(Field::GetFieldSizeInformation(t_1.p(), field));
                    t_1.live()
                }));
            }
        }
        result
    }

    /// Classifies a struct as containing tagged data, untagged data, or both.
    pub unsafe fn ClassifyContents(this: *const Self) -> Flags<i32> {
        let mut result: Flags<i32> = <Flags<i32>>::base_new_T_a7beb(struct_type_classification_flag::kEmpty);
        let range_1: *const vector_Field = rt::ok!(AggregateType::fields(this as *const AggregateType));
        for struct_field in rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_) {
            let field_type = (*struct_field).name_and_type.type_;
            if ((**(field_type as *const *const Type_vtable)).IsSubtypeOf)(
                field_type,
                rt::ok!(TypeOracle::GetStrongTaggedType()),
            ) {
                <Flags<i32>>::base_op_or_assign_T_4c4fb(
                    &raw mut result,
                    struct_type_classification_flag::kStrongTagged,
                );
            } else if ((**(field_type as *const *const Type_vtable)).IsSubtypeOf)(
                field_type,
                rt::ok!(TypeOracle::GetTaggedType()),
            ) {
                <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut result, struct_type_classification_flag::kWeakTagged);
            } else {
                let mut field_as_struct: __Cr_optional_15d95<*const Self> = Type::StructSupertype(field_type);
                if field_as_struct.__Cr_to_bool_const_b2e93() {
                    <Flags<i32>>::base_op_or_assign_T_f2a39(
                        &raw mut result,
                        rt::ok!(Self::ClassifyContents(*__Cr_optional_15d95::<*const Self>::__Cr_op_deref_67575(
                            &raw mut field_as_struct
                        ))),
                    );
                } else {
                    <Flags<i32>>::base_op_or_assign_T_4c4fb(
                        &raw mut result,
                        struct_type_classification_flag::kUntagged,
                    );
                }
            }
        }
        result
    }
}

impl Type {
    pub unsafe fn ComputeName(
        ret: *mut basic_string<i8>,
        basename: *const basic_string<i8>,
        specialized_from: *mut MaybeSpecializationKey,
    ) {
        if !MaybeSpecializationKey::__Cr_to_bool_const_a5a8d(specialized_from) {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, basename);
            return;
        }
        if (*MaybeSpecializationKey::__Cr_op_arrow_85e75(specialized_from)).generic
            == rt::ok!(TypeOracle::GetConstReferenceGeneric())
        {
            rt::ok!(ToString_i8_array_ref_Type_ref_40::<8>(
                ret,
                rt::literal(b"const &\0"),
                *vector_const_Type_ptr::op_index(
                    &raw mut (*MaybeSpecializationKey::__Cr_op_arrow_85e75(specialized_from)).specialized_types,
                    0
                )
            ));
            return;
        }
        if (*MaybeSpecializationKey::__Cr_op_arrow_85e75(specialized_from)).generic
            == rt::ok!(TypeOracle::GetMutableReferenceGeneric())
        {
            rt::ok!(ToString_i8_array_ref_Type_ref_40::<2>(
                ret,
                rt::literal(b"&\0"),
                *vector_const_Type_ptr::op_index(
                    &raw mut (*MaybeSpecializationKey::__Cr_op_arrow_85e75(specialized_from)).specialized_types,
                    0
                )
            ));
            return;
        }
        rt::local!(s, stringstream);
        stringstream::ctor(s);
        let _s = rt::guard(s);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                basename,
            ),
            c"<".as_ptr(),
        );
        let mut first = true;
        {
            let range_1 = &raw mut (*MaybeSpecializationKey::__Cr_op_arrow_85e75(specialized_from)).specialized_types;
            for t in rt::values(vector_const_Type_ptr::begin(range_1).__i_, vector_const_Type_ptr::end(range_1).__i_) {
                if !first {
                    op_shl_char_traits_i8_i8_ptr(
                        (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c", ".as_ptr(),
                    );
                }
                {
                    rt::temp!(t_1, basic_string<i8>);
                    op_shl_i8_char_traits_i8_allocator_i8(
                        (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        {
                            rt::ok!(Self::ToString(t_1.p(), t));
                            t_1.live()
                        },
                    );
                }
                first = false;
            }
        }
        op_shl_char_traits_i8_i8_ptr(
            (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c">".as_ptr(),
        );
        stringstream::str__const(ret, s);
    }
}

impl StructType {
    pub unsafe fn SimpleNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, &raw const (*(*(*this).decl_).base.name).value);
    }
}

impl Type {
    pub unsafe fn MatchUnaryGeneric(type_: *const Self, generic: *mut GenericType) -> __Cr_optional_15d95<*const Self> {
        if !MaybeSpecializationKey::__Cr_to_bool_const_a5a8d(Self::GetSpecializedFrom(type_)) {
            return __Cr_optional_15d95::<*const Self>::__Cr_new_nullopt_t_f9edb(nullopt);
        }
        let key: *const SpecializationKey<GenericType> =
            MaybeSpecializationKey::__Cr_value_const_0be17(Self::GetSpecializedFrom(type_));
        if (*key).generic != generic || vector_const_Type_ptr::size(&raw const (*key).specialized_types) != 1 {
            return __Cr_optional_15d95::<*const Self>::__Cr_new_nullopt_t_f9edb(nullopt);
        }
        __Cr_optional_15d95::<*const Self>::__Cr_new_T_389_124fd(*vector_const_Type_ptr::op_index_const(
            &raw const (*key).specialized_types,
            0,
        ))
    }
}

impl AggregateType {
    pub unsafe fn Methods(ret: *mut vector_Method_ptr, this: *const Self, name: *const basic_string<i8>) {
        if !(*(this as *mut Self)).is_finalized_ {
            rt::ok!(((**(this as *const *const AggregateType_vtable)).Finalize)(this));
        }
        let mut result: vector_Method_ptr = vector_Method_ptr::new();
        let _result = rt::guard(&raw mut result);
        {
            rt::temp!(t_1, AggregateType_Methods_Lambda);
            copy_if_0b51(
                vector_Method_ptr::begin_const(&raw const (*this).methods_),
                vector_Method_ptr::end_const(&raw const (*this).methods_),
                back_inserter::<vector_Method_ptr>(&raw mut result),
                {
                    let v_2 = t_1.p();
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*v_2).name, name);
                    t_1.live()
                },
            );
        }
        if vector_Method_ptr::empty(&raw const result) && !Type::parent(this as *const Type).is_null() {
            let mut aggregate_parent: __Cr_optional_15d95<*const Self> =
                Type::AggregateSupertype(Type::parent(this as *const Type));
            if aggregate_parent.__Cr_to_bool_const_b2e93() {
                rt::ok!(Self::Methods(
                    ret,
                    *__Cr_optional_15d95::<*const Self>::__Cr_op_deref_67575(&raw mut aggregate_parent),
                    name
                ));
                return;
            }
        }
        *ret = vector_Method_ptr::__Cr_new_T_8c437(&raw mut result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateType_Methods_Lambda {
    pub name: basic_string<i8>,
}

impl rt::Destroy for AggregateType_Methods_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateType_Methods_Lambda) { AggregateType_Methods_Lambda::dtor(this) }
}

impl AggregateType_Methods_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, macro_: *mut Macro) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8_string_ref(
            Callable::ReadableName(macro_ as *const Callable),
            &raw const (*this).name,
        )
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name); }
}

impl StructType {
    pub unsafe fn ToExplicitString(ret: *mut basic_string<i8>, this: *const Self) {
        op_add_i8_char_traits_i8_allocator_i8(
            ret,
            c"struct ".as_ptr(),
            AggregateType::name(this as *const AggregateType),
        );
    }

    pub unsafe fn Finalize(this: *const Self) {
        if (*(&raw const (*this).base as *mut AggregateType)).is_finalized_ {
            return;
        }
        {
            rt::local!(scope_activator, ContextualVariable_Scope<CurrentScope, *mut Scope>);
            ContextualVariable_Scope::<CurrentScope, *mut Scope>::base_ctor_T_39_a03a3::<Namespace>(
                scope_activator,
                AggregateType::nspace(this as *const AggregateType),
            );
            let _scope_activator = rt::guard(scope_activator);
            rt::local!(position_activator, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
            ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_SourcePosition_ref_39(position_activator, &raw const (*((*this).decl_ as *const AstNode)).pos);
            let _position_activator = rt::guard(position_activator);
            rt::ok!(TypeVisitor::VisitStructMethods(this as *mut Self, (*this).decl_));
        }
        (*(&raw const (*this).base as *mut AggregateType)).is_finalized_ = true;
        rt::ok!(AggregateType::CheckForDuplicateFields(this as *const AggregateType));
    }
}

impl ClassType {
    pub unsafe fn ctor(
        this: *mut Self,
        parent: *const Type,
        nspace: *mut Namespace,
        name: *const basic_string<i8>,
        flags: Flags<i32>,
        generates: *const basic_string<i8>,
        decl: *const ClassDeclaration,
        alias: *const TypeAlias,
    ) {
        AggregateType::ctor(
            this as *mut AggregateType,
            type_base_kind::kClassType,
            parent,
            nspace,
            name,
            &mut rt::scoped(MaybeSpecializationKey::__Cr_new_nullopt_t_77985(nullopt)).0,
        );

        *(this as *mut *const rt::Table) = &raw const ClassType_VTABLE.0.0.slots as *const rt::Table;
        (*this).size_ = ResidueClass::Unknown();
        (*this).flags_ = flags;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).generates_, generates);

        (*this).decl_ = decl;
        (*this).alias_ = alias;
        (*this).own_instance_type_ = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        (*this).instance_type_range_ = optional_pair_i32_i32::__Cr_new_9b70d();
    }

    pub unsafe fn GetGeneratedTNodeTypeNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).generates_);
    }

    pub unsafe fn GetGeneratedTypeNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            if Type::IsConstexpr(this as *const Type) {
                rt::ok!(Type::GetGeneratedTNodeTypeName(ret, this as *const Type));
            } else {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    ret,
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"TNode<".as_ptr(), {
                            rt::ok!(Type::GetGeneratedTNodeTypeName(t_2.p(), this as *const Type));
                            t_2.live()
                        });
                        t_1.live()
                    },
                    c">".as_ptr(),
                );
            }
        }
    }

    pub unsafe fn ToExplicitString(ret: *mut basic_string<i8>, this: *const Self) {
        op_add_i8_char_traits_i8_allocator_i8(
            ret,
            c"class ".as_ptr(),
            AggregateType::name(this as *const AggregateType),
        );
    }

    pub unsafe fn AllowInstantiation(this: *const Self) -> bool {
        (!Self::IsExtern(this) || Namespace::IsDefaultNamespace(AggregateType::nspace(this as *const AggregateType)))
            && !Self::IsAbstract(this)
    }

    pub unsafe fn Finalize(this: *const Self) {
        if (*(&raw const (*this).base as *mut AggregateType)).is_finalized_ {
            return;
        }
        rt::local!(scope_activator, ContextualVariable_Scope<CurrentScope, *mut Scope>);
        ContextualVariable_Scope::<CurrentScope, *mut Scope>::ctor_Scope_ptr_ref(
            scope_activator,
            Declarable::ParentScope((*this).alias_ as *const Declarable),
        );
        let _scope_activator = rt::guard(scope_activator);
        rt::local!(position_activator, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
        ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_SourcePosition_ref_39(position_activator, &raw const (*((*this).decl_ as *const AstNode)).pos);
        let _position_activator = rt::guard(position_activator);
        rt::ok!(TypeVisitor::VisitClassFieldsAndMethods(this as *mut Self, (*this).decl_));
        (*(&raw const (*this).base as *mut AggregateType)).is_finalized_ = true;
        rt::ok!(AggregateType::CheckForDuplicateFields(this as *const AggregateType));
    }

    pub unsafe fn ComputeAllFields(ret: *mut vector_Field, this: *const Self) {
        *ret = vector_Field::new();
        let _all_fields = rt::guard(ret);
        let super_class: *const Self = Self::GetSuperClass(this);
        if !super_class.is_null() {
            {
                rt::temp!(t_1, vector_Field);
                vector_Field::op_assign_vector_Field_ref(ret, {
                    rt::ok!(Self::ComputeAllFields(t_1.p(), super_class));
                    t_1.live()
                });
            }
        }
        let fields: *const vector_Field = rt::ok!(AggregateType::fields(this as *const AggregateType));
        vector_Field::insert___wrap_iter_const_Field_ptr_0(
            ret,
            __wrap_iter::<*const Field>::new_T_56(vector_Field::end(ret)),
            vector_Field::begin_const(fields),
            vector_Field::end_const(fields),
        );
        core::mem::forget(_all_fields);
    }

    pub unsafe fn ComputeHeaderFields(ret: *mut vector_Field, this: *const Self) {
        *ret = vector_Field::new();
        let _result = rt::guard(ret);
        {
            rt::local!(range_1, vector_Field);
            Self::ComputeAllFields(range_1, this);
            let _range_1 = rt::guard(range_1);
            for field in rt::each(vector_Field::begin(range_1).__i_, vector_Field::end(range_1).__i_) {
                if __Cr_optional_15d95::<ClassFieldIndexInfo>::__Cr_to_bool_const_7821f(&raw const (*field).index)
                    && !(*field).index_is_constant
                {
                    break;
                }
                // The header is allowed to end with an optional padding field of size 0.
                vector_Field::__Cr_push_back_Field_ref_e4073(ret, field);
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn ComputeArrayFields(ret: *mut vector_Field, this: *const Self) {
        *ret = vector_Field::new();
        let _result = rt::guard(ret);
        {
            rt::local!(range_1, vector_Field);
            Self::ComputeAllFields(range_1, this);
            let _range_1 = rt::guard(range_1);
            for field in rt::each(vector_Field::begin(range_1).__i_, vector_Field::end(range_1).__i_) {
                if !__Cr_optional_15d95::<ClassFieldIndexInfo>::__Cr_to_bool_const_7821f(&raw const (*field).index)
                    || (*field).index_is_constant
                {
                    // The header is allowed to end with an optional padding field of size 0.
                    continue;
                }
                vector_Field::__Cr_push_back_Field_ref_e4073(ret, field);
            }
        }
        core::mem::forget(_result);
    }

    /// TODO(turbofan): We should no longer pass around types as const pointers, so
    /// that we can avoid mutable fields and const initializers for
    /// late-initialized portions of types like this one.
    pub unsafe fn InitializeInstanceTypes(
        this: *const Self,
        own: __Cr_optional_15d95<i32>,
        range: optional_pair_i32_i32,
    ) {
        (*(this as *mut Self)).own_instance_type_ = own;
        optional_pair_i32_i32::op_assign_optional_pair_i32_i32_ref(
            &raw mut (*(this as *mut Self)).instance_type_range_,
            &raw const range,
        );
    }

    pub unsafe fn OwnInstanceType(this: *const Self) -> __Cr_optional_15d95<i32> {
        (*(this as *mut Self)).own_instance_type_
    }

    pub unsafe fn InstanceTypeRange(this: *const Self) -> optional_pair_i32_i32 {
        (*(this as *mut Self)).instance_type_range_
    }
}

pub unsafe fn ComputeSlotKindsHelper(
    slots: *mut vector_ObjectSlotKind,
    start_offset: usize,
    fields: *const vector_Field,
) {
    let mut offset = start_offset;
    for field in rt::each(vector_Field::begin_const(fields).__i_, vector_Field::end_const(fields).__i_) {
        let field_size: usize = {
            rt::temp!(t_1, tuple_usize_string);
            *get_0_usize_string_1102({
                Field::GetFieldSizeInformation(t_1.p(), field);
                t_1.live()
            })
        };
        // Support optional padding fields.
        if field_size == 0 {
            continue;
        }
        let slot_index: usize = rt::div(offset, TargetArchitecture::TaggedSize());
        // Rounding-up division to find the number of slots occupied by all the
        // fields up to and including the current one.
        let used_slots: usize = rt::div(
            offset.wrapping_add(field_size).wrapping_add(TargetArchitecture::TaggedSize()).wrapping_sub(1),
            TargetArchitecture::TaggedSize(),
        );
        while used_slots > vector_ObjectSlotKind::size(slots) {
            vector_ObjectSlotKind::push_back(slots, object_slot_kind::kNoPointer);
        }
        let type_ = (*field).name_and_type.type_;
        let mut struct_type: __Cr_optional_15d95<*const StructType> = Type::StructSupertype(type_);
        if struct_type.__Cr_to_bool_const_b2e93() {
            ComputeSlotKindsHelper(
                slots,
                offset,
                AggregateType::fields(*__Cr_optional_15d95::<*const StructType>::__Cr_op_deref_67575(
                    &raw mut struct_type,
                ) as *const AggregateType),
            );
        } else {
            let kind: ObjectSlotKind =
                if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, TypeOracle::GetObjectType()) {
                    if (*field).custom_weak_marking {
                        object_slot_kind::kCustomWeakPointer
                    } else {
                        object_slot_kind::kStrongPointer
                    }
                } else if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, TypeOracle::GetTaggedType()) {
                    object_slot_kind::kMaybeObjectPointer
                } else {
                    object_slot_kind::kNoPointer
                };
            *vector_ObjectSlotKind::at(slots, slot_index) = kind;
        }
        offset = offset.wrapping_add(field_size);
    }
}

impl ClassType {
    /// The slots of an object are the tagged pointer sized offsets in an object
    /// that may or may not require GC visiting. These helper functions determine
    /// what kind of GC visiting the individual slots require.
    pub unsafe fn ComputeHeaderSlotKinds(ret: *mut vector_ObjectSlotKind, this: *const Self) {
        *ret = vector_ObjectSlotKind::new();
        let _result = rt::guard(ret);
        rt::local!(header_fields, vector_Field);
        Self::ComputeHeaderFields(header_fields, this);
        let _header_fields = rt::guard(header_fields);
        ComputeSlotKindsHelper(ret, 0, header_fields);
        core::mem::forget(_result);
    }

    pub unsafe fn ComputeArraySlotKind(this: *const Self) -> __Cr_optional_15d95<u8> {
        let mut kinds: vector_ObjectSlotKind = vector_ObjectSlotKind::new();
        let _kinds = rt::guard(&raw mut kinds);
        {
            rt::temp!(t_1, vector_Field);
            ComputeSlotKindsHelper(&raw mut kinds, 0, {
                Self::ComputeArrayFields(t_1.p(), this);
                t_1.live()
            });
        }
        if vector_ObjectSlotKind::empty(&raw const kinds) {
            return __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt);
        }
        sort___wrap_iter_ObjectSlotKind_ptr(
            vector_ObjectSlotKind::begin(&raw mut kinds),
            vector_ObjectSlotKind::end(&raw mut kinds),
        );
        if *vector_ObjectSlotKind::front(&raw mut kinds) == *vector_ObjectSlotKind::back(&raw mut kinds) {
            return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(*vector_ObjectSlotKind::front(&raw mut kinds));
        }
        if *vector_ObjectSlotKind::front(&raw mut kinds) == object_slot_kind::kStrongPointer
            && *vector_ObjectSlotKind::back(&raw mut kinds) == object_slot_kind::kMaybeObjectPointer
        {
            return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(object_slot_kind::kMaybeObjectPointer);
        }
        {
            rt::temp!(t_2, MessageBuilder);
            {
                MessageBuilder::Throw({
                    Error_i8_array_ref_80::<66>(
                        t_2.p(),
                        rt::literal(b"Array fields mix types with different GC visitation requirements.\0"),
                    );
                    t_2.live()
                });
                return rt::nothing();
            }
        }
    }

    pub unsafe fn HasNoPointerSlotsExceptMap(this: *const Self) -> bool {
        rt::local!(header_slot_kinds, vector_ObjectSlotKind);
        Self::ComputeHeaderSlotKinds(header_slot_kinds, this);
        let _header_slot_kinds = rt::guard(header_slot_kinds);
        for i in 1..vector_ObjectSlotKind::size(header_slot_kinds) {
            if *vector_ObjectSlotKind::op_index(header_slot_kinds, i) != object_slot_kind::kNoPointer {
                return false;
            }
        }
        let mut slot: __Cr_optional_15d95<u8> = Self::ComputeArraySlotKind(this);
        if slot.__Cr_to_bool_const_b2e93() {
            if *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut slot) != object_slot_kind::kNoPointer {
                return false;
            }
        }
        true
    }

    pub unsafe fn HasDynamicIndexedFieldsIncludingInParents(this: *const Self) -> bool {
        for field in rt::each(
            vector_Field::begin_const(&raw const (*this).base.fields_).__i_,
            vector_Field::end_const(&raw const (*this).base.fields_).__i_,
        ) {
            if __optional_storage_base_ClassFieldIndexInfo::__Cr_has_value_const_8f61d(
                &raw const (*field).index.base.base.base.base.base,
            ) && !(*field).index_is_constant
            {
                return true;
            }
        }
        let parent: *const Self = Self::GetSuperClass(this);
        if !parent.is_null() {
            return Self::HasDynamicIndexedFieldsIncludingInParents(parent);
        }
        false
    }

    pub unsafe fn GetFieldPreceding(this: *const Self, field_index: usize) -> *const Field {
        if field_index > 0 {
            return vector_Field::op_index_const(&raw const (*this).base.fields_, field_index - 1);
        }
        let parent: *const Self = Self::GetSuperClass(this);
        if !parent.is_null() {
            return Self::GetFieldPreceding(parent, vector_Field::size(&raw const (*parent).base.fields_));
        }
        std::ptr::null::<Field>()
    }

    /// Given that the field exists in this class or a superclass, returns the
    /// specific class that declared the field.
    pub unsafe fn GetClassDeclaringField(this: *const Self, f: *const Field) -> *const Self {
        for field in rt::each(
            vector_Field::begin_const(&raw const (*this).base.fields_).__i_,
            vector_Field::end_const(&raw const (*this).base.fields_).__i_,
        ) {
            if op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                &raw const (*f).name_and_type.name,
                &raw const (*field).name_and_type.name,
            ) {
                return this;
            }
        }
        Self::GetClassDeclaringField(Self::GetSuperClass(this), f)
    }

    pub unsafe fn GetSliceMacroName(ret: *mut basic_string<i8>, this: *const Self, field: *const Field) {
        let declarer: *const Self = Self::GetClassDeclaringField(this, field);
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8(
                        t_1.p(),
                        c"FieldSlice".as_ptr(),
                        AggregateType::name(declarer as *const AggregateType),
                    );
                    t_1.live()
                },
                {
                    CamelifyString(t_2.p(), &raw const (*field).name_and_type.name);
                    t_2.live()
                },
            );
        }
    }

    pub unsafe fn GenerateAccessors(this: *mut Self) {
        let mut at_or_after_dynamic_indexed_field = false;
        let parent: *const Self = Self::GetSuperClass(this);
        if !parent.is_null() {
            at_or_after_dynamic_indexed_field = Self::HasDynamicIndexedFieldsIncludingInParents(parent);
        }
        // For each field, construct AST snippets that implement a CSA accessor
        // function. The implementation iterator will turn the snippets into code.
        let mut field_index: usize = 0;
        while field_index < vector_Field::size(&raw const (*this).base.fields_) {
            'next: {
                let field: *mut Field = vector_Field::op_index(&raw mut (*this).base.fields_, field_index);
                if (*field).name_and_type.type_ == rt::ok!(TypeOracle::GetVoidType()) {
                    break 'next;
                }
                at_or_after_dynamic_indexed_field = at_or_after_dynamic_indexed_field
                    || (__optional_storage_base_ClassFieldIndexInfo::__Cr_has_value_const_8f61d(
                        &raw const (*field).index.base.base.base.base.base,
                    ) && !(*field).index_is_constant);
                rt::local!(position_activator, ContextualVariable_Scope<CurrentSourcePosition, SourcePosition>);
                ContextualVariable_Scope::<CurrentSourcePosition, SourcePosition>::ctor_SourcePosition_ref_39(
                    position_activator,
                    &raw mut (*field).pos,
                );
                let _position_activator = rt::guard(position_activator);
                let parameter: *mut IdentifierExpression = {
                    rt::temp!(t_1, basic_string<i8>);
                    MakeIdentifierExpression({
                        <basic_string<i8>>::ctor_0(t_1.p(), c"o".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_1.live()
                    })
                };
                let index: *mut IdentifierExpression = {
                    rt::temp!(t_2, basic_string<i8>);
                    MakeIdentifierExpression({
                        <basic_string<i8>>::ctor_0(t_2.p(), c"i".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    })
                };
                rt::local!(camel_field_name, basic_string<i8>);
                CamelifyString(camel_field_name, &raw const (*field).name_and_type.name);
                let _camel_field_name = rt::guard(camel_field_name);
                if at_or_after_dynamic_indexed_field
                    || __optional_storage_base_ClassFieldIndexInfo::__Cr_has_value_const_8f61d(
                        &raw const (*field).index.base.base.base.base.base,
                    )
                {
                    if !__optional_storage_base_ClassFieldIndexInfo::__Cr_has_value_const_8f61d(
                        &raw const (*field).index.base.base.base.base.base,
                    ) {
                        // There's no fundamental reason we couldn't generate functions to get
                        // references instead of slices, but it's not yet implemented.
                        {
                            ReportError::<67>(rt::literal(
                                b"Torque doesn't yet support non-indexed fields after indexed fields\0",
                            ));
                            return rt::nothing();
                        };
                    }
                    rt::ok!(Self::GenerateSliceAccessor(this, field_index));
                }
                // For now, only generate indexed accessors for simple types
                if __optional_storage_base_ClassFieldIndexInfo::__Cr_has_value_const_8f61d(
                    &raw const (*field).index.base.base.base.base.base,
                ) && TypeBase::IsStructType((*field).name_and_type.type_ as *const TypeBase)
                {
                    break 'next;
                }
                // An explicit index is only used for indexed fields not marked as optional.
                // Optional fields implicitly load or store item zero.
                let use_index =
                    __Cr_optional_15d95::<ClassFieldIndexInfo>::__Cr_to_bool_const_7821f(&raw const (*field).index)
                        && !(*__Cr_optional_15d95::<ClassFieldIndexInfo>::__Cr_op_arrow_35013(&raw mut (*field).index))
                            .optional;
                // Load accessor
                let mut load_macro_name = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t_3, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        &raw mut load_macro_name,
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_3.p(),
                                c"Load".as_ptr(),
                                AggregateType::name(this as *const AggregateType),
                            );
                            t_3.live()
                        },
                        camel_field_name,
                    );
                }
                let _load_macro_name = rt::guard(&raw mut load_macro_name);
                rt::local!(load_signature, Signature);
                Signature::ctor(load_signature);
                let _load_signature = rt::guard(load_signature);
                __Cr_vector_Identifier_ptr_91199::__Cr_push_back_T_208ff(
                    &raw mut (*load_signature).parameter_names,
                    MakeNode_Identifier_const_i8_ptr(c"o".as_ptr()),
                );
                vector_const_Type_ptr::__Cr_push_back_T_208ff(
                    &raw mut (*load_signature).parameter_types.types,
                    this as *const Type,
                );
                if use_index {
                    __Cr_vector_Identifier_ptr_91199::__Cr_push_back_T_208ff(
                        &raw mut (*load_signature).parameter_names,
                        MakeNode_Identifier_const_i8_ptr(c"i".as_ptr()),
                    );
                    vector_const_Type_ptr::__Cr_push_back_T_208ff(
                        &raw mut (*load_signature).parameter_types.types,
                        rt::ok!(TypeOracle::GetIntPtrType()),
                    );
                }
                (*load_signature).parameter_types.var_args = false;
                (*load_signature).return_type = (*field).name_and_type.type_;
                let mut load_expression: *mut Expression = {
                    rt::temp!(t_4, basic_string<i8>);
                    &raw mut (*MakeFieldAccessExpression(parameter as *mut Expression, {
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_4.p(), &raw const (*field).name_and_type.name);
                        t_4.live()
                    }))
                    .base
                    .base
                };
                if use_index {
                    load_expression = MakeNode_da61(load_expression, index) as *mut Expression;
                }
                let load_body = MakeNode_ReturnStatement_Expression_ptr(load_expression) as *mut Statement;
                let load_macro: *mut Macro = rt::ok!(Declarations::DeclareMacro(
                    &raw const load_macro_name,
                    true,
                    &mut rt::scoped(optional_string::__Cr_new_nullopt_t_77985(nullopt)).0,
                    load_signature,
                    __Cr_optional_15d95::<*mut Statement>::__Cr_new_T_389_124fd(load_body),
                    &mut rt::scoped(optional_string::__Cr_new_nullopt_t_77985(nullopt)).0,
                    true
                ));
                Declarable::SetIdentifierPosition(load_macro as *mut Declarable, &raw const (*field).pos);
                if GlobalContext::collect_kythe_data() {
                    KytheData::AddFunctionDefinition(load_macro as *mut Callable);
                }
                // Store accessor
                if !(*field).const_qualified {
                    let value: *mut IdentifierExpression = {
                        rt::temp!(t_5, basic_string<i8>);
                        MakeIdentifierExpression({
                            <basic_string<i8>>::ctor_0(t_5.p(), c"v".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_5.live()
                        })
                    };
                    let mut store_macro_name = rt::room!(basic_string<i8>);
                    {
                        rt::temp!(t_6, basic_string<i8>);
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                            &raw mut store_macro_name,
                            {
                                op_add_i8_char_traits_i8_allocator_i8(
                                    t_6.p(),
                                    c"Store".as_ptr(),
                                    AggregateType::name(this as *const AggregateType),
                                );
                                t_6.live()
                            },
                            camel_field_name,
                        );
                    }
                    let _store_macro_name = rt::guard(&raw mut store_macro_name);
                    rt::local!(store_signature, Signature);
                    Signature::ctor(store_signature);
                    let _store_signature = rt::guard(store_signature);
                    __Cr_vector_Identifier_ptr_91199::__Cr_push_back_T_208ff(
                        &raw mut (*store_signature).parameter_names,
                        MakeNode_Identifier_const_i8_ptr(c"o".as_ptr()),
                    );
                    vector_const_Type_ptr::__Cr_push_back_T_208ff(
                        &raw mut (*store_signature).parameter_types.types,
                        this as *const Type,
                    );
                    if use_index {
                        __Cr_vector_Identifier_ptr_91199::__Cr_push_back_T_208ff(
                            &raw mut (*store_signature).parameter_names,
                            MakeNode_Identifier_const_i8_ptr(c"i".as_ptr()),
                        );
                        vector_const_Type_ptr::__Cr_push_back_T_208ff(
                            &raw mut (*store_signature).parameter_types.types,
                            rt::ok!(TypeOracle::GetIntPtrType()),
                        );
                    }
                    __Cr_vector_Identifier_ptr_91199::__Cr_push_back_T_208ff(
                        &raw mut (*store_signature).parameter_names,
                        MakeNode_Identifier_const_i8_ptr(c"v".as_ptr()),
                    );
                    vector_const_Type_ptr::__Cr_push_back_T_dbd19(
                        &raw mut (*store_signature).parameter_types.types,
                        (*field).name_and_type.type_,
                    );
                    (*store_signature).parameter_types.var_args = false;
                    // TODO(danno): Store macros probably should return their value argument
                    (*store_signature).return_type = rt::ok!(TypeOracle::GetVoidType());
                    let mut store_expression: *mut Expression = {
                        rt::temp!(t_7, basic_string<i8>);
                        &raw mut (*MakeFieldAccessExpression(parameter as *mut Expression, {
                            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                                t_7.p(),
                                &raw const (*field).name_and_type.name,
                            );
                            t_7.live()
                        }))
                        .base
                        .base
                    };
                    if use_index {
                        store_expression = MakeNode_da61(store_expression, index) as *mut Expression;
                    }
                    let store_body =
                        MakeNode::<AssignmentExpression>(MakeNode_5dae(store_expression, value)) as *mut Statement;
                    let store_macro: *mut Macro = rt::ok!(Declarations::DeclareMacro(
                        &raw const store_macro_name,
                        true,
                        &mut rt::scoped(optional_string::__Cr_new_nullopt_t_77985(nullopt)).0,
                        store_signature,
                        __Cr_optional_15d95::<*mut Statement>::__Cr_new_T_389_124fd(store_body),
                        &mut rt::scoped(optional_string::__Cr_new_nullopt_t_77985(nullopt)).0,
                        false
                    ));
                    Declarable::SetIdentifierPosition(store_macro as *mut Declarable, &raw const (*field).pos);
                    if GlobalContext::collect_kythe_data() {
                        KytheData::AddFunctionDefinition(store_macro as *mut Callable);
                    }
                }
            }
            field_index += 1;
        }
    }

    pub unsafe fn GenerateSliceAccessor(this: *mut Self, field_index: usize) {
        // Generate a Torque macro for getting a Slice to this field. This macro can
        // be called by the dot operator for this field. In Torque, this function for
        // class "ClassName" and field "field_name" and field type "FieldType" would
        // be written as one of the following:
        //
        // If the field has a known offset (in this example, 16):
        // FieldSliceClassNameFieldName(o: ClassName) {
        //   return torque_internal::unsafe::New{Const,Mutable}Slice<FieldType>(
        //     /*object:*/ o,
        //     /*offset:*/ 16,
        //     /*length:*/ torque_internal::%IndexedFieldLength<ClassName>(
        //                     o, "field_name")
        //   );
        // }
        //
        // If the field has an unknown offset, and the previous field is named p, is
        // not const, and is of type PType with size 4:
        // FieldSliceClassNameFieldName(o: ClassName) {
        //   const previous = %FieldSlice<ClassName, MutableSlice<PType>>(o, "p");
        //   return torque_internal::unsafe::New{Const,Mutable}Slice<FieldType>(
        //     /*object:*/ o,
        //     /*offset:*/ previous.offset + 4 * previous.length,
        //     /*length:*/ torque_internal::%IndexedFieldLength<ClassName>(
        //                     o, "field_name")
        //   );
        // }
        let field = vector_Field::op_index(&raw mut (*this).base.fields_, field_index) as *const Field;
        rt::local!(macro_name, basic_string<i8>);
        Self::GetSliceMacroName(macro_name, this, field);
        let _macro_name = rt::guard(macro_name);
        rt::local!(signature, Signature);
        Signature::ctor(signature);
        let _signature = rt::guard(signature);
        let parameter_identifier: *mut Identifier = MakeNode_Identifier_const_i8_ptr(c"o".as_ptr());
        __Cr_vector_Identifier_ptr_91199::__Cr_push_back_T_dbd19(
            &raw mut (*signature).parameter_names,
            parameter_identifier,
        );
        vector_const_Type_ptr::__Cr_push_back_T_208ff(&raw mut (*signature).parameter_types.types, this as *const Type);
        (*signature).parameter_types.var_args = false;
        (*signature).return_type = if (*field).const_qualified {
            rt::ok!(TypeOracle::GetConstSliceType((*field).name_and_type.type_))
        } else {
            rt::ok!(TypeOracle::GetMutableSliceType((*field).name_and_type.type_))
        };
        let mut statements: __Cr_vector_Statement_ptr_8e4f4 = __Cr_vector_Statement_ptr_8e4f4::new();
        let _statements = rt::guard(&raw mut statements);
        let parameter: *mut IdentifierExpression = MakeNode_810f(parameter_identifier);
        let mut offset_expression: *mut Expression;
        if (*field).offset.base.base.base.base.base.__Cr_has_value_const_bef97() {
            offset_expression = MakeNode_f263(IntegerLiteral::new_usize(
                *__Cr_optional_15d95::<usize>::__Cr_op_deref_const_d5249(&raw const (*field).offset),
            )) as *mut Expression;
        } else {
            let previous: *const Field = Self::GetFieldPreceding(this, field_index);
            let previous_slice_type: *const Type = if (*previous).const_qualified {
                rt::ok!(TypeOracle::GetConstSliceType((*previous).name_and_type.type_))
            } else {
                rt::ok!(TypeOracle::GetMutableSliceType((*previous).name_and_type.type_))
            };
            // %FieldSlice<ClassName, MutableSlice<PType>>(o, "p")
            let previous_expression: *mut Expression = {
                rt::temp!(t_2, [basic_string<i8>; 1]);
                rt::temp!(t_1, vector_string);
                rt::temp!(t_4, basic_string<i8>);
                let mut t_8 = rt::room!([*mut TypeExpression; 2]);
                rt::temp!(t_5, vector_TypeExpression_ptr);
                rt::temp!(t_7, basic_string<i8>);
                let mut t_9 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_6, __Cr_vector_Expression_ptr_8aae8);
                rt::temp!(t_10, __Cr_vector_Identifier_ptr_91199);
                MakeCallExpression_IdentifierExpression_ptr(
                    MakeIdentifierExpression_vector_string(
                        {
                            vector_string::__Cr_ctor_initializer_list_string_bb016(
                                t_1.p(),
                                initializer_list::<basic_string<i8>> {
                                    __begin_: {
                                        let a_3 = t_2.p() as *mut basic_string<i8>;
                                        <basic_string<i8>>::ctor_0(
                                            a_3,
                                            c"torque_internal".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_2.live()
                                    } as *const basic_string<i8>,
                                    __size_: 1,
                                },
                            );
                            t_1.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(t_4.p(), c"%FieldSlice".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_4.live()
                        },
                        {
                            vector_TypeExpression_ptr::__Cr_ctor_T_65955(
                                t_5.p(),
                                initializer_list::<*mut TypeExpression> {
                                    __begin_: {
                                        t_8 = [
                                            MakeNode_5b97(this) as *mut TypeExpression,
                                            MakeNode_65c2(previous_slice_type) as *mut TypeExpression,
                                        ];
                                        &raw const t_8
                                    } as *const *mut TypeExpression,
                                    __size_: 2,
                                },
                            );
                            t_5.live()
                        },
                    ),
                    {
                        __Cr_vector_Expression_ptr_8aae8::__Cr_ctor_T_65955(
                            t_6.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_9 = [
                                        parameter as *mut Expression,
                                        MakeNode_StringLiteralExpression_string({
                                            StringLiteralQuote(t_7.p(), &raw const (*previous).name_and_type.name);
                                            t_7.live()
                                        }) as *mut Expression,
                                    ];
                                    &raw const t_9
                                } as *const *mut Expression,
                                __size_: 2,
                            },
                        );
                        t_6.live()
                    },
                    {
                        *t_10.p() = __Cr_vector_Identifier_ptr_91199::new();
                        t_10.live()
                    },
                ) as *mut Expression
            };
            // const previous = %FieldSlice<ClassName, MutableSlice<PType>>(o, "p");
            let define_previous: *mut Statement = {
                rt::temp!(t_11, basic_string<i8>);
                MakeConstDeclarationStatement(
                    {
                        <basic_string<i8>>::ctor_0(t_11.p(), c"previous".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_11.live()
                    },
                    previous_expression,
                ) as *mut Statement
            };
            __Cr_vector_Statement_ptr_8e4f4::__Cr_push_back_T_dbd19(&raw mut statements, define_previous);
            // 4
            let mut previous_element_size: usize = 0;
            {
                rt::temp!(t_12, __Cr_optional_695cf<tuple_usize_string, __optional_move_base_tuple_usize_string_0>);
                let a_13 = __Cr_optional_695cf::<tuple_usize_string, __optional_move_base_tuple_usize_string_0>::__Cr_op_deref_a3bed({
                    rt::ok!(SizeOf(t_12.p(), (*previous).name_and_type.type_));
                    t_12.live()
                });
                tuple_usize_ref___ignore_type_ref::__Cr_op_assign_usize_string_0_tuple_usize_string_ref_853_27145(
                    &mut tie_usize_const___ignore_type(&raw mut previous_element_size, ignore_.p()),
                    a_13,
                );
            }
            let previous_element_size_expression =
                MakeNode_f263(IntegerLiteral::new_usize(previous_element_size)) as *mut Expression;
            // previous.length
            let previous_length_expression: *mut Expression = {
                rt::temp!(t_14, basic_string<i8>);
                rt::temp!(t_15, basic_string<i8>);
                &raw mut (*MakeFieldAccessExpression(
                    MakeIdentifierExpression({
                        <basic_string<i8>>::ctor_0(t_14.p(), c"previous".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_14.live()
                    }) as *mut Expression,
                    {
                        <basic_string<i8>>::ctor_0(t_15.p(), c"length".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_15.live()
                    },
                ))
                .base
                .base
            };
            // previous.offset
            let previous_offset_expression: *mut Expression = {
                rt::temp!(t_16, basic_string<i8>);
                rt::temp!(t_17, basic_string<i8>);
                &raw mut (*MakeFieldAccessExpression(
                    MakeIdentifierExpression({
                        <basic_string<i8>>::ctor_0(t_16.p(), c"previous".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_16.live()
                    }) as *mut Expression,
                    {
                        <basic_string<i8>>::ctor_0(t_17.p(), c"offset".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_17.live()
                    },
                ))
                .base
                .base
            };
            // 4 * previous.length
            // In contrast to the code used for allocation, we don't need overflow
            // checks here because we already know all the offsets fit into memory.
            {
                rt::temp!(t_18, basic_string<i8>);
                let mut t_20 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_19, __Cr_vector_Expression_ptr_8aae8);
                rt::temp!(t_21, __Cr_vector_Identifier_ptr_91199);
                offset_expression = MakeCallExpression(
                    {
                        <basic_string<i8>>::ctor_0(t_18.p(), c"*".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_18.live()
                    },
                    {
                        __Cr_vector_Expression_ptr_8aae8::__Cr_ctor_T_65955(
                            t_19.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_20 = [previous_element_size_expression, previous_length_expression];
                                    &raw const t_20
                                } as *const *mut Expression,
                                __size_: 2,
                            },
                        );
                        t_19.live()
                    },
                    {
                        *t_21.p() = __Cr_vector_Identifier_ptr_91199::new();
                        t_21.live()
                    },
                ) as *mut Expression;
            }
            // previous.offset + 4 * previous.length
            {
                rt::temp!(t_22, basic_string<i8>);
                let mut t_24 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_23, __Cr_vector_Expression_ptr_8aae8);
                rt::temp!(t_25, __Cr_vector_Identifier_ptr_91199);
                offset_expression = MakeCallExpression(
                    {
                        <basic_string<i8>>::ctor_0(t_22.p(), c"+".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_22.live()
                    },
                    {
                        __Cr_vector_Expression_ptr_8aae8::__Cr_ctor_T_65955(
                            t_23.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_24 = [previous_offset_expression, offset_expression];
                                    &raw const t_24
                                } as *const *mut Expression,
                                __size_: 2,
                            },
                        );
                        t_23.live()
                    },
                    {
                        *t_25.p() = __Cr_vector_Identifier_ptr_91199::new();
                        t_25.live()
                    },
                ) as *mut Expression;
            }
        }
        // torque_internal::%IndexedFieldLength<ClassName>(o, "field_name")
        let length_expression: *mut Expression = {
            rt::temp!(t_27, [basic_string<i8>; 1]);
            rt::temp!(t_26, vector_string);
            rt::temp!(t_29, basic_string<i8>);
            let mut t_33 = rt::room!([*mut TypeExpression; 1]);
            rt::temp!(t_30, vector_TypeExpression_ptr);
            rt::temp!(t_32, basic_string<i8>);
            let mut t_34 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_31, __Cr_vector_Expression_ptr_8aae8);
            rt::temp!(t_35, __Cr_vector_Identifier_ptr_91199);
            MakeCallExpression_IdentifierExpression_ptr(
                MakeIdentifierExpression_vector_string(
                    {
                        vector_string::__Cr_ctor_initializer_list_string_bb016(
                            t_26.p(),
                            initializer_list::<basic_string<i8>> {
                                __begin_: {
                                    let a_28 = t_27.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::ctor_0(
                                        a_28,
                                        c"torque_internal".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_27.live()
                                } as *const basic_string<i8>,
                                __size_: 1,
                            },
                        );
                        t_26.live()
                    },
                    {
                        <basic_string<i8>>::ctor_0(
                            t_29.p(),
                            c"%IndexedFieldLength".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_29.live()
                    },
                    {
                        vector_TypeExpression_ptr::__Cr_ctor_T_65955(
                            t_30.p(),
                            initializer_list::<*mut TypeExpression> {
                                __begin_: {
                                    t_33 = [MakeNode_5b97(this) as *mut TypeExpression];
                                    &raw const t_33
                                } as *const *mut TypeExpression,
                                __size_: 1,
                            },
                        );
                        t_30.live()
                    },
                ),
                {
                    __Cr_vector_Expression_ptr_8aae8::__Cr_ctor_T_65955(
                        t_31.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_34 = [
                                    parameter as *mut Expression,
                                    MakeNode_StringLiteralExpression_string({
                                        StringLiteralQuote(t_32.p(), &raw const (*field).name_and_type.name);
                                        t_32.live()
                                    }) as *mut Expression,
                                ];
                                &raw const t_34
                            } as *const *mut Expression,
                            __size_: 2,
                        },
                    );
                    t_31.live()
                },
                {
                    *t_35.p() = __Cr_vector_Identifier_ptr_91199::new();
                    t_35.live()
                },
            ) as *mut Expression
        };
        // torque_internal::unsafe::New{Const,Mutable}Slice<FieldType>(
        //   /*object:*/ o,
        //   /*offset:*/ <<offset_expression>>,
        //   /*length:*/ torque_internal::%IndexedFieldLength<ClassName>(
        //                   o, "field_name")
        // )
        let new_struct: *mut IdentifierExpression = {
            rt::temp!(t_37, [basic_string<i8>; 2]);
            rt::temp!(t_36, vector_string);
            rt::temp!(t_39, basic_string<i8>);
            let mut t_41 = rt::room!([*mut TypeExpression; 1]);
            rt::temp!(t_40, vector_TypeExpression_ptr);
            MakeIdentifierExpression_vector_string(
                {
                    vector_string::__Cr_ctor_initializer_list_string_bb016(
                        t_36.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                {
                                    let a_38 = t_37.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::ctor_0(
                                        a_38,
                                        c"torque_internal".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::ctor_0(
                                        a_38.add(1),
                                        c"unsafe".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                }
                                t_37.live()
                            } as *const basic_string<i8>,
                            __size_: 2,
                        },
                    );
                    t_36.live()
                },
                {
                    <basic_string<i8>>::ctor_0(
                        t_39.p(),
                        if (*field).const_qualified { c"NewConstSlice".as_ptr() } else { c"NewMutableSlice".as_ptr() },
                        rt::zeroed!(allocator<i8>),
                    );
                    t_39.live()
                },
                {
                    vector_TypeExpression_ptr::__Cr_ctor_T_65955(
                        t_40.p(),
                        initializer_list::<*mut TypeExpression> {
                            __begin_: {
                                t_41 = [MakeNode_65c2((*field).name_and_type.type_) as *mut TypeExpression];
                                &raw const t_41
                            } as *const *mut TypeExpression,
                            __size_: 1,
                        },
                    );
                    t_40.live()
                },
            )
        };
        let slice_expression: *mut Expression = {
            let mut t_43 = rt::room!([*mut Expression; 3]);
            rt::temp!(t_42, __Cr_vector_Expression_ptr_8aae8);
            rt::temp!(t_44, __Cr_vector_Identifier_ptr_91199);
            MakeCallExpression_IdentifierExpression_ptr(
                new_struct,
                {
                    __Cr_vector_Expression_ptr_8aae8::__Cr_ctor_T_65955(
                        t_42.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_43 = [parameter as *mut Expression, offset_expression, length_expression];
                                &raw const t_43
                            } as *const *mut Expression,
                            __size_: 3,
                        },
                    );
                    t_42.live()
                },
                {
                    *t_44.p() = __Cr_vector_Identifier_ptr_91199::new();
                    t_44.live()
                },
            ) as *mut Expression
        };
        __Cr_vector_Statement_ptr_8e4f4::__Cr_push_back_T_208ff(
            &raw mut statements,
            MakeNode_ReturnStatement_Expression_ptr(slice_expression) as *mut Statement,
        );
        let block = MakeNode_BlockStatement_06aa(
            /* deferred= */ false,
            &mut rt::scoped(__Cr_vector_Statement_ptr_8e4f4::__Cr_new_T_8c437(&raw mut statements)).0,
        ) as *mut Statement;
        let macro_: *mut Macro = rt::ok!(Declarations::DeclareMacro(
            macro_name,
            true,
            &mut rt::scoped(optional_string::__Cr_new_nullopt_t_77985(nullopt)).0,
            signature,
            __Cr_optional_15d95::<*mut Statement>::__Cr_new_T_389_124fd(block),
            &mut rt::scoped(optional_string::__Cr_new_nullopt_t_77985(nullopt)).0,
            true
        ));
        Declarable::SetIdentifierPosition(macro_ as *mut Declarable, &raw const (*field).pos);
        if GlobalContext::collect_kythe_data() {
            KytheData::AddFunctionDefinition(macro_ as *mut Callable);
        }
        if Self::ShouldGenerateCppObjectLayoutDefinitionAsserts(this) {
            GlobalContext::EnsureInCCDebugOutputList(
                TorqueMacro::cast(macro_ as *mut Declarable),
                Declarable::Position(macro_ as *const Declarable).source,
            );
        }
    }

    pub unsafe fn HasStaticSize(this: *const Self) -> bool {
        if Type::IsSubtypeOf(this as *const Type, rt::ok!(TypeOracle::GetJSObjectType())) && !Self::IsShape(this) {
            return false;
        }
        ResidueClass::SingleValue(&rt::ok!(Self::size(this))).base.base.base.base.base.__Cr_has_value_const_bef97()
    }

    pub unsafe fn AttributedToFile(this: *const Self) -> SourceId {
        let in_test_directory: bool = {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            StringStartsWith(
                {
                    <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                        t_1.p(),
                        SourceFileMap::PathFromV8Root(Self::GetPosition(this).source),
                        0,
                        usize::MAX,
                    );
                    t_1.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"test/".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
            )
        };
        if !in_test_directory && (Self::IsExtern(this) || Self::ShouldExport(this)) {
            return Self::GetPosition(this).source;
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            SourceFileMap::GetSourceId({
                <basic_string<i8>>::ctor_0(
                    t_3.p(),
                    c"src/objects/torque-defined-classes.tq".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_3.live()
            })
        }
    }
}

pub unsafe fn PrintSignature(os: *mut ostream, sig: *const Signature, with_names: bool) {
    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
    let mut i: usize = 0;
    while i < vector_const_Type_ptr::size(&raw const (*sig).parameter_types.types) {
        if i == 0 && (*sig).implicit_count != 0 {
            op_shl_char_traits_i8_i8_ptr(os, c"implicit ".as_ptr());
        }
        if (*sig).implicit_count > 0 && (*sig).implicit_count == i {
            op_shl_char_traits_i8_i8_ptr(os, c")(".as_ptr());
        } else if i > 0 {
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        }
        if with_names && !__Cr_vector_Identifier_ptr_91199::empty(&raw const (*sig).parameter_names) {
            if i < __Cr_vector_Identifier_ptr_91199::size(&raw const (*sig).parameter_names) {
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::torque::ast::op_shl(
                        os,
                        *__Cr_vector_Identifier_ptr_91199::op_index_const(&raw const (*sig).parameter_names, i),
                    ),
                    c": ".as_ptr(),
                );
            }
        }
        rt::ok!(op_shl(os, *vector_const_Type_ptr::op_index_const(&raw const (*sig).parameter_types.types, i)));
        i += 1;
    }
    if (*sig).parameter_types.var_args {
        if !__Cr_vector_Identifier_ptr_91199::empty(&raw const (*sig).parameter_names) {
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(os, c"...".as_ptr());
    }
    op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    rt::ok!(op_shl(op_shl_char_traits_i8_i8_ptr(os, c": ".as_ptr()), (*sig).return_type));
    if LabelDeclarationVector::empty(&raw const (*sig).labels) {
        return;
    }
    op_shl_char_traits_i8_i8_ptr(os, c" labels ".as_ptr());
    let mut i: usize = 0;
    while i < LabelDeclarationVector::size(&raw const (*sig).labels) {
        if i > 0 {
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        }
        crate::src::torque::ast::op_shl(
            os,
            (*LabelDeclarationVector::op_index_const(&raw const (*sig).labels, i)).name,
        );
        if !vector_const_Type_ptr::empty(
            &raw const (*LabelDeclarationVector::op_index_const(&raw const (*sig).labels, i)).types,
        ) {
            op_shl_char_traits_i8_i8_ptr(
                rt::ok!(op_shl_vector_const_Type_ptr_ref(
                    op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr()),
                    &raw const (*LabelDeclarationVector::op_index_const(&raw const (*sig).labels, i)).types
                )),
                c")".as_ptr(),
            );
        }
        i += 1;
    }
}

pub unsafe fn op_shl_NameAndType_ref(os: *mut ostream, name_and_type: *const NameAndType) -> *mut ostream {
    op_shl_i8_char_traits_i8_allocator_i8(os, &raw const (*name_and_type).name);
    op_shl_char_traits_i8_i8_ptr(os, c": ".as_ptr());
    op_shl(os, (*name_and_type).type_);
    os
}

pub unsafe fn op_shl_Field_ref(os: *mut ostream, field: *const Field) -> *mut ostream {
    op_shl_NameAndType_ref(os, &raw const (*field).name_and_type);
    if (*field).custom_weak_marking {
        op_shl_char_traits_i8_i8_ptr(os, c" (custom weak)".as_ptr());
    }
    os
}

pub unsafe fn op_shl_Signature_ref(os: *mut ostream, sig: *const Signature) -> *mut ostream {
    rt::ok!(PrintSignature(os, sig, true));
    os
}

pub unsafe fn op_shl_vector_const_Type_ptr_ref(os: *mut ostream, types: *const vector_const_Type_ptr) -> *mut ostream {
    rt::ok!(PrintCommaSeparatedList_vector_const_Type_ptr(os, types));
    os
}

pub unsafe fn op_shl_ParameterTypes_ref(os: *mut ostream, p: *const ParameterTypes) -> *mut ostream {
    rt::ok!(PrintCommaSeparatedList_vector_const_Type_ptr(os, &raw const (*p).types));
    if (*p).var_args {
        if !vector_const_Type_ptr::empty(&raw const (*p).types) {
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(os, c"...".as_ptr());
    }
    os
}

impl Signature {
    pub unsafe fn HasSameTypesAs(this: *const Self, other: *const Self, mode: ParameterMode) -> bool {
        rt::local!(compare_types, vector_const_Type_ptr);
        vector_const_Type_ptr::__Cr_ctor_T_7b1d7(compare_types, Self::types(this));
        let _compare_types = rt::guard(compare_types);
        rt::local!(other_compare_types, vector_const_Type_ptr);
        vector_const_Type_ptr::__Cr_ctor_T_7b1d7(other_compare_types, Self::types(other));
        let _other_compare_types = rt::guard(other_compare_types);
        if mode == parameter_mode::kIgnoreImplicit {
            {
                rt::temp!(t_1, vector_const_Type_ptr);
                vector_const_Type_ptr::__Cr_op_assign_T_b4737(compare_types, {
                    Self::GetExplicitTypes(t_1.p(), this);
                    t_1.live()
                });
            }
            {
                rt::temp!(t_2, vector_const_Type_ptr);
                vector_const_Type_ptr::__Cr_op_assign_T_b4737(other_compare_types, {
                    Self::GetExplicitTypes(t_2.p(), other);
                    t_2.live()
                });
            }
        }
        if !(op_eq_const_Type_ptr_2185(compare_types, other_compare_types)
            && (*this).parameter_types.var_args == (*other).parameter_types.var_args
            && (*this).return_type == (*other).return_type)
        {
            return false;
        }
        if LabelDeclarationVector::size(&raw const (*this).labels)
            != LabelDeclarationVector::size(&raw const (*other).labels)
        {
            return false;
        }
        let mut i: usize = 0;
        for l in rt::each(
            LabelDeclarationVector::begin_const(&raw const (*this).labels).__i_,
            LabelDeclarationVector::end_const(&raw const (*this).labels).__i_,
        ) {
            let is_3 = !op_eq_const_Type_ptr_2185(
                &raw const (*l).types,
                &raw const (*LabelDeclarationVector::op_index_const(&raw const (*other).labels, i)).types,
            );
            i = i.wrapping_add(1);
            if is_3 {
                return false;
            }
        }
        true
    }
}

pub unsafe fn FirstTypeIsContext(parameter_types: *const vector_const_Type_ptr) -> bool {
    !vector_const_Type_ptr::empty(parameter_types)
        && (*vector_const_Type_ptr::op_index_const(parameter_types, 0) == rt::ok!(TypeOracle::GetContextType())
            || *vector_const_Type_ptr::op_index_const(parameter_types, 0) == rt::ok!(TypeOracle::GetNoContextType()))
}

impl Signature {
    pub unsafe fn HasContextParameter(this: *const Self) -> bool { rt::ok!(FirstTypeIsContext(Self::types(this))) }
}

impl BuiltinPointerType {
    pub unsafe fn HasContextParameter(this: *const Self) -> bool {
        rt::ok!(FirstTypeIsContext(Self::parameter_types(this)))
    }
}

pub unsafe fn IsAssignableFrom(to: *const Type, from: *const Type) -> bool {
    if to == from {
        return true;
    }
    if ((**(from as *const *const Type_vtable)).IsSubtypeOf)(from, to) {
        return true;
    }
    rt::ok!(TypeOracle::ImplicitlyConvertableFrom(to, from)).base.base.base.base.base.__Cr_has_value_const_bef97()
}

pub unsafe fn op_lt(a: *const Type, b: *const Type) -> bool { Type::id(a) < Type::id(b) }

pub unsafe fn ProjectStructField(
    ret: *mut VisitResult,
    structure: *mut VisitResult,
    fieldname: *const basic_string<i8>,
) {
    let mut begin: BottomOffset = (*VisitResult::stack_range(structure)).begin();
    // Check constructor this super classes for fields.
    let type_ = *__Cr_optional_15d95::<*const StructType>::__Cr_op_deref_cb595(&mut Type::StructSupertype(
        VisitResult::type_(structure),
    ));
    let fields: *const vector_Field = rt::ok!(AggregateType::fields(type_ as *const AggregateType));
    for field in rt::each(vector_Field::begin_const(fields).__i_, vector_Field::end_const(fields).__i_) {
        let end: BottomOffset = begin.op_add(rt::ok!(LoweredSlotCount((*field).name_and_type.type_)));
        if op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const (*field).name_and_type.name, fieldname) {
            VisitResult::ctor_Type_ptr_StackRange(ret, (*field).name_and_type.type_, StackRange::new(begin, end));
            return;
        }
        begin = end;
    }
    {
        torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_4c997::<9, 28, 2>(
            rt::literal(b"struct '\0"),
            AggregateType::name(type_ as *const AggregateType),
            rt::literal(b"' doesn't contain a field '\0"),
            fieldname,
            rt::literal(b"'\0"),
        );
        return rt::nothing();
    }
}

pub unsafe fn AppendLoweredTypes(type_: *const Type, result: *mut vector_const_Type_ptr) {
    if ((**(type_ as *const *const Type_vtable)).IsConstexpr)(type_) {
        return;
    }
    if Type::IsVoidOrNever(type_) {
        return;
    }
    let mut s: __Cr_optional_15d95<*const StructType> = Type::StructSupertype(type_);
    if s.__Cr_to_bool_const_b2e93() {
        let range_1: *const vector_Field = rt::ok!(AggregateType::fields(
            *__Cr_optional_15d95::<*const StructType>::__Cr_op_deref_67575(&raw mut s) as *const AggregateType
        ));
        for field in rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_) {
            rt::ok!(AppendLoweredTypes((*field).name_and_type.type_, result));
        }
    } else {
        vector_const_Type_ptr::__Cr_push_back_T_dbd19(result, type_);
    }
}

pub unsafe fn LowerType(ret: *mut vector_const_Type_ptr, type_: *const Type) {
    *ret = vector_const_Type_ptr::new();
    let _result = rt::guard(ret);
    rt::ok!(AppendLoweredTypes(type_, ret));
    core::mem::forget(_result);
}

pub unsafe fn LoweredSlotCount(type_: *const Type) -> usize {
    rt::temp!(t_1, vector_const_Type_ptr);
    vector_const_Type_ptr::size({
        rt::ok!(LowerType(t_1.p(), type_));
        t_1.live()
    })
}

pub unsafe fn LowerParameterTypes(ret: *mut vector_const_Type_ptr, parameters: *const vector_const_Type_ptr) {
    *ret = vector_const_Type_ptr::new();
    let _result = rt::guard(ret);
    for t in rt::values(
        vector_const_Type_ptr::begin_const(parameters).__i_,
        vector_const_Type_ptr::end_const(parameters).__i_,
    ) {
        rt::ok!(AppendLoweredTypes(t, ret));
    }
    core::mem::forget(_result);
}

pub unsafe fn LowerParameterTypes_ParameterTypes_ref(
    ret: *mut vector_const_Type_ptr,
    parameter_types: *const ParameterTypes,
    arg_count: usize,
) {
    rt::ok!(LowerParameterTypes(ret, &raw const (*parameter_types).types));
    let _result = rt::guard(ret);
    let mut i: usize = vector_const_Type_ptr::size(&raw const (*parameter_types).types);
    while i < arg_count {
        rt::ok!(AppendLoweredTypes(rt::ok!(TypeOracle::GetObjectType()), ret));
        i += 1;
    }
    core::mem::forget(_result);
}

impl VisitResult {
    pub unsafe fn NeverResult(ret: *mut Self) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        (*ret).type_ = rt::ok!(TypeOracle::GetNeverType());
        core::mem::forget(_result);
    }

    pub unsafe fn TopTypeResult(ret: *mut Self, top_reason: *mut basic_string<i8>, from_type: *const Type) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        {
            rt::temp!(t_1, basic_string<i8>);
            (*ret).type_ = TypeOracle::GetTopType(
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_1.p(), top_reason);
                    t_1.live()
                },
                from_type,
            ) as *const Type;
        }
        core::mem::forget(_result);
    }
}

impl Field {
    /// TODO(danno): This likely should be refactored, the handling of the types
    /// using the universal grab-bag utility with std::tie, as well as the
    /// reliance of string types is quite clunky.
    pub unsafe fn GetFieldSizeInformation(ret: *mut tuple_usize_string, this: *const Self) {
        rt::local!(optional, __Cr_optional_695cf<tuple_usize_string, __optional_move_base_tuple_usize_string_0>);
        rt::ok!(SizeOf(optional, (*this).name_and_type.type_));
        let _optional = rt::guard(optional);
        if __optional_storage_base_tuple_usize_string::__Cr_has_value_const_c7ad7(
            &raw const (*optional).base.base.base.base.base,
        ) {
            tuple_usize_string::__Cr_ctor_tuple_usize_string_ref_9d393(ret, __Cr_optional_695cf::<tuple_usize_string, __optional_move_base_tuple_usize_string_0>::__Cr_op_deref_6c06b(optional));
            return;
        }
        {
            rt::temp!(t_1, MessageBuilder);
            {
                MessageBuilder::Throw(MessageBuilder::Position(
                    {
                        rt::ok!(Error_i8_array_ref_Type_ref_i8_array_ref_80::<16, 25>(
                            t_1.p(),
                            rt::literal(b"fields of type \0"),
                            (*this).name_and_type.type_,
                            rt::literal(b" are not (yet) supported\0")
                        ));
                        t_1.live()
                    },
                    (*this).pos,
                ));
                return rt::nothing();
            }
        }
    }
}

impl Type {
    pub unsafe fn AlignmentLog2(this: *const Self) -> usize {
        if !Self::parent(this).is_null() {
            let this_1 = Self::parent(this);
            return rt::ok!(((**(this_1 as *const *const Type_vtable)).AlignmentLog2)(this_1));
        }
        TargetArchitecture::TaggedSize()
    }
}

impl AbstractType {
    pub unsafe fn AlignmentLog2(this: *const Self) -> usize {
        let mut alignment: usize = if this as *const Type == rt::ok!(TypeOracle::GetTaggedType()) {
            TargetArchitecture::TaggedSize()
        } else if this as *const Type == rt::ok!(TypeOracle::GetRawPtrType()) {
            TargetArchitecture::RawPtrSize()
        } else if this as *const Type == rt::ok!(TypeOracle::GetExternalPointerType()) {
            TargetArchitecture::ExternalPointerSize()
        } else if this as *const Type == rt::ok!(TypeOracle::GetCppHeapPointerType()) {
            TargetArchitecture::CppHeapPointerSize()
        } else if this as *const Type == rt::ok!(TypeOracle::GetTrustedPointerType()) {
            TargetArchitecture::TrustedPointerSize()
        } else if this as *const Type == rt::ok!(TypeOracle::GetProtectedPointerType()) {
            TargetArchitecture::ProtectedPointerSize()
        } else if this as *const Type == rt::ok!(TypeOracle::GetVoidType()) {
            1
        } else if this as *const Type == rt::ok!(TypeOracle::GetInt8Type()) {
            kUInt8Size as usize
        } else if this as *const Type == rt::ok!(TypeOracle::GetUint8Type()) {
            kUInt8Size as usize
        } else if this as *const Type == rt::ok!(TypeOracle::GetInt16Type()) {
            kUInt16Size as usize
        } else if this as *const Type == rt::ok!(TypeOracle::GetUint16Type()) {
            kUInt16Size as usize
        } else if this as *const Type == rt::ok!(TypeOracle::GetInt32Type()) {
            kInt32Size as usize
        } else if this as *const Type == rt::ok!(TypeOracle::GetUint32Type()) {
            kInt32Size as usize
        } else if this as *const Type == rt::ok!(TypeOracle::GetFloat64Type()) {
            kDoubleSize as usize
        } else if this as *const Type == rt::ok!(TypeOracle::GetInt64Type()) {
            kInt64Size as usize
        } else if this as *const Type == rt::ok!(TypeOracle::GetUint64Type()) {
            kUInt64Size as usize
        } else if this as *const Type == rt::ok!(TypeOracle::GetIntPtrType()) {
            TargetArchitecture::RawPtrSize()
        } else if this as *const Type == rt::ok!(TypeOracle::GetUIntPtrType()) {
            TargetArchitecture::RawPtrSize()
        } else {
            return rt::ok!(Type::AlignmentLog2(this as *const Type));
        };
        alignment = alignment.min(TargetArchitecture::TaggedSize());
        WhichPowerOfTwo_usize(alignment) as usize
    }
}

impl StructType {
    pub unsafe fn AlignmentLog2(this: *const Self) -> usize {
        if this as *const Type == rt::ok!(TypeOracle::GetFloat64OrUndefinedOrHoleType()) {
            let this_1 = rt::ok!(TypeOracle::GetFloat64Type());
            return rt::ok!(((**(this_1 as *const *const Type_vtable)).AlignmentLog2)(this_1));
        }
        let mut alignment_log_2: usize = 0;
        let range_1: *const vector_Field = rt::ok!(AggregateType::fields(this as *const AggregateType));
        for field in rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_) {
            alignment_log_2 =
                alignment_log_2.max(rt::ok!(((**((*field).name_and_type.type_ as *const *const Type_vtable))
                    .AlignmentLog2)((*field).name_and_type.type_)));
        }
        alignment_log_2
    }
}

impl Field {
    pub unsafe fn ValidateAlignment(this: *const Self, mut at_offset: ResidueClass) {
        let type_ = (*this).name_and_type.type_;
        let mut struct_type: __Cr_optional_15d95<*const StructType> = Type::StructSupertype(type_);
        if struct_type.__Cr_to_bool_const_b2e93()
            && op_ne_f6c6(&raw const struct_type, &rt::ok!(TypeOracle::GetFloat64OrUndefinedOrHoleType()))
        {
            let range_1: *const vector_Field = rt::ok!(AggregateType::fields(
                *__Cr_optional_15d95::<*const StructType>::__Cr_op_deref_67575(&raw mut struct_type)
                    as *const AggregateType
            ));
            for field in rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_) {
                rt::ok!(Self::ValidateAlignment(field, at_offset));
                let field_size: usize = {
                    rt::temp!(t_1, tuple_usize_string);
                    *get_0_usize_string_1102({
                        rt::ok!(Self::GetFieldSizeInformation(t_1.p(), field));
                        t_1.live()
                    })
                };
                ResidueClass::op_add_assign(
                    &raw mut at_offset,
                    &ResidueClass::new(field_size, ResidueClass::kMaxModulusLog2),
                );
            }
        } else {
            let alignment_log_2: usize = rt::ok!(((**((*this).name_and_type.type_ as *const *const Type_vtable))
                .AlignmentLog2)((*this).name_and_type.type_));
            if ResidueClass::AlignmentLog2(&raw const at_offset) < alignment_log_2 {
                {
                    let mut t_3 = rt::room!(usize);
                    rt::temp!(t_2, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            Error_i8_array_ref_0a74(
                                t_2.p(),
                                rt::literal(b"field \0"),
                                &raw const (*this).name_and_type.name,
                                rt::literal(b" at offset \0"),
                                &raw mut at_offset,
                                rt::literal(b" is not \0"),
                                {
                                    t_3 = 1usize.wrapping_shl(alignment_log_2 as u32);
                                    &raw mut t_3
                                },
                                rt::literal(b"-byte aligned.\0"),
                            );
                            t_2.live()
                        },
                        (*this).pos,
                    );
                }
            }
        }
    }
}

pub unsafe fn SizeOf(
    ret: *mut __Cr_optional_695cf<tuple_usize_string, __optional_move_base_tuple_usize_string_0>,
    type_: *const Type,
) {
    rt::local!(size_string, basic_string<i8>);
    <basic_string<i8>>::ctor(size_string);
    let _size_string = rt::guard(size_string);
    let size: usize;
    if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetTaggedType())) {
        size = TargetArchitecture::TaggedSize();
        <basic_string<i8>>::op_assign_i8_ptr(size_string, c"kTaggedSize".as_ptr());
    } else if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetRawPtrType())) {
        size = TargetArchitecture::RawPtrSize();
        <basic_string<i8>>::op_assign_i8_ptr(size_string, c"kSystemPointerSize".as_ptr());
    } else if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(
        type_,
        rt::ok!(TypeOracle::GetExternalPointerType()),
    ) {
        size = TargetArchitecture::ExternalPointerSize();
        <basic_string<i8>>::op_assign_i8_ptr(size_string, c"kExternalPointerSlotSize".as_ptr());
    } else if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(
        type_,
        rt::ok!(TypeOracle::GetCppHeapPointerType()),
    ) {
        size = TargetArchitecture::CppHeapPointerSize();
        <basic_string<i8>>::op_assign_i8_ptr(size_string, c"kCppHeapPointerSlotSize".as_ptr());
    } else if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(
        type_,
        rt::ok!(TypeOracle::GetTrustedPointerType()),
    ) {
        size = TargetArchitecture::TrustedPointerSize();
        <basic_string<i8>>::op_assign_i8_ptr(size_string, c"kTrustedPointerSize".as_ptr());
    } else if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(
        type_,
        rt::ok!(TypeOracle::GetProtectedPointerType()),
    ) {
        size = TargetArchitecture::ProtectedPointerSize();
        <basic_string<i8>>::op_assign_i8_ptr(size_string, c"kTaggedSize".as_ptr());
    } else if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetVoidType())) {
        size = 0;
        <basic_string<i8>>::op_assign_i8_ptr(size_string, c"0".as_ptr());
    } else if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetInt8Type())) {
        size = kUInt8Size as usize;
        <basic_string<i8>>::op_assign_i8_ptr(size_string, c"kUInt8Size".as_ptr());
    } else if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetUint8Type())) {
        size = kUInt8Size as usize;
        <basic_string<i8>>::op_assign_i8_ptr(size_string, c"kUInt8Size".as_ptr());
    } else if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetInt16Type())) {
        size = kUInt16Size as usize;
        <basic_string<i8>>::op_assign_i8_ptr(size_string, c"kUInt16Size".as_ptr());
    } else if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetUint16Type())) {
        size = kUInt16Size as usize;
        <basic_string<i8>>::op_assign_i8_ptr(size_string, c"kUInt16Size".as_ptr());
    } else if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetInt32Type())) {
        size = kInt32Size as usize;
        <basic_string<i8>>::op_assign_i8_ptr(size_string, c"kInt32Size".as_ptr());
    } else if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetUint32Type())) {
        size = kInt32Size as usize;
        <basic_string<i8>>::op_assign_i8_ptr(size_string, c"kInt32Size".as_ptr());
    } else if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetFloat64Type())) {
        size = kDoubleSize as usize;
        <basic_string<i8>>::op_assign_i8_ptr(size_string, c"kDoubleSize".as_ptr());
    } else if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetInt64Type())) {
        size = kInt64Size as usize;
        <basic_string<i8>>::op_assign_i8_ptr(size_string, c"kInt64Size".as_ptr());
    } else if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetUint64Type())) {
        size = kUInt64Size as usize;
        <basic_string<i8>>::op_assign_i8_ptr(size_string, c"kUInt64Size".as_ptr());
    } else if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetIntPtrType())) {
        size = TargetArchitecture::RawPtrSize();
        <basic_string<i8>>::op_assign_i8_ptr(size_string, c"kIntptrSize".as_ptr());
    } else if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetUIntPtrType())) {
        size = TargetArchitecture::RawPtrSize();
        <basic_string<i8>>::op_assign_i8_ptr(size_string, c"kIntptrSize".as_ptr());
    } else {
        let mut struct_type: __Cr_optional_15d95<*const StructType> = Type::StructSupertype(type_);
        if struct_type.__Cr_to_bool_const_b2e93() {
            if type_ == rt::ok!(TypeOracle::GetFloat64OrUndefinedOrHoleType()) {
                size = kDoubleSize as usize;
                <basic_string<i8>>::op_assign_i8_ptr(size_string, c"kDoubleSize".as_ptr());
            } else {
                size = rt::ok!(StructType::PackedSize(*__Cr_optional_15d95::<*const StructType>::__Cr_op_deref_67575(
                    &raw mut struct_type
                )));
                {
                    rt::temp!(t_1, basic_string<i8>);
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(size_string, {
                        to_string_usize(t_1.p(), size);
                        t_1.live()
                    });
                }
            }
        } else {
            *ret =
                __Cr_optional_695cf::<tuple_usize_string, __optional_move_base_tuple_usize_string_0>::__Cr_new_5e35f();
            return;
        }
    }
    {
        rt::temp!(t_2, tuple_usize_string);
        __Cr_optional_695cf::<tuple_usize_string, __optional_move_base_tuple_usize_string_0>::ctor_tuple_usize_string_0(
            ret,
            {
                make_tuple_usize_ref_string_ref(t_2.p(), size, size_string);
                t_2.live()
            },
        );
    }
}

pub unsafe fn IsAnyUnsignedInteger(type_: *const Type) -> bool {
    type_ == rt::ok!(TypeOracle::GetUint32Type())
        || type_ == rt::ok!(TypeOracle::GetUint31Type())
        || type_ == rt::ok!(TypeOracle::GetUint16Type())
        || type_ == rt::ok!(TypeOracle::GetUint8Type())
        || type_ == rt::ok!(TypeOracle::GetUIntPtrType())
}

pub unsafe fn IsAllowedAsBitField(type_: *const Type) -> bool {
    if TypeBase::IsBitFieldStructType(type_ as *const TypeBase) {
        // No nested bitfield structs for now. We could reconsider if there's a
        // compelling use case.
        return false;
    }
    // Any integer-ish type, including bools and enums which inherit from integer
    // types, are allowed. Note, however, that we always zero-extend during
    // decoding regardless of signedness.
    rt::ok!(IsPointerSizeIntegralType(type_)) || rt::ok!(Is32BitIntegralType(type_))
}

pub unsafe fn IsPointerSizeIntegralType(type_: *const Type) -> bool {
    ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetUIntPtrType()))
        || ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetIntPtrType()))
}

pub unsafe fn Is32BitIntegralType(type_: *const Type) -> bool {
    ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetUint32Type()))
        || ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetInt32Type()))
        || ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetBoolType()))
}

pub unsafe fn ExtractSimpleFieldArraySize(
    ret: *mut __Cr_optional_695cf<NameAndType, __optional_move_base_NameAndType_0>,
    class_type: *const ClassType,
    array_size: *mut Expression,
) {
    let identifier: *mut IdentifierExpression = IdentifierExpression::DynamicCast(array_size as *mut AstNode);
    if identifier.is_null()
        || !vector_TypeExpression_ptr::empty(&raw const (*identifier).generic_arguments)
        || !vector_string::empty(&raw const (*identifier).namespace_qualification)
    {
        *ret = __Cr_optional_695cf::<NameAndType, __optional_move_base_NameAndType_0>::__Cr_new_5e35f();
        return;
    }
    if !AggregateType::HasField(class_type as *const AggregateType, &raw const (*(*identifier).name).value) {
        *ret = __Cr_optional_695cf::<NameAndType, __optional_move_base_NameAndType_0>::__Cr_new_5e35f();
        return;
    }
    __Cr_optional_695cf::<NameAndType, __optional_move_base_NameAndType_0>::ctor_NameAndType_ref_0(
        ret,
        &raw const (*AggregateType::LookupField(
            class_type as *const AggregateType,
            &raw const (*(*identifier).name).value,
        ))
        .name_and_type,
    );
}

impl Type {
    pub unsafe fn GetRuntimeType(ret: *mut basic_string<i8>, this: *const Self) {
        if ((**(this as *const *const Type_vtable)).IsSubtypeOf)(this, rt::ok!(TypeOracle::GetSmiType())) {
            <basic_string<i8>>::ctor_0(ret, c"Tagged<Smi>".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if ((**(this as *const *const Type_vtable)).IsSubtypeOf)(this, rt::ok!(TypeOracle::GetTaggedType())) {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    ret,
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Tagged<".as_ptr(), {
                            rt::ok!(Self::GetGeneratedTNodeTypeName(t_2.p(), this));
                            t_2.live()
                        });
                        t_1.live()
                    },
                    c">".as_ptr(),
                );
            }
            return;
        }
        let mut struct_type: __Cr_optional_15d95<*const StructType> = Self::StructSupertype(this);
        if struct_type.__Cr_to_bool_const_b2e93() {
            rt::local!(result, stringstream);
            stringstream::ctor(result);
            let _result = rt::guard(result);
            op_shl_char_traits_i8_i8_ptr(
                (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"std::tuple<".as_ptr(),
            );
            let mut first = true;
            {
                rt::local!(range_1, vector_const_Type_ptr);
                rt::ok!(LowerType(
                    range_1,
                    *__Cr_optional_15d95::<*const StructType>::__Cr_op_deref_67575(&raw mut struct_type) as *const Self
                ));
                let _range_1 = rt::guard(range_1);
                for field_type in
                    rt::values(vector_const_Type_ptr::begin(range_1).__i_, vector_const_Type_ptr::end(range_1).__i_)
                {
                    if !first {
                        op_shl_char_traits_i8_i8_ptr(
                            (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c", ".as_ptr(),
                        );
                    }
                    first = false;
                    {
                        rt::temp!(t_3, basic_string<i8>);
                        op_shl_i8_char_traits_i8_allocator_i8(
                            (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            {
                                rt::ok!(((**(field_type as *const *const Type_vtable)).GetRuntimeType)(
                                    t_3.p(),
                                    field_type
                                ));
                                t_3.live()
                            },
                        );
                    }
                }
            }
            op_shl_char_traits_i8_i8_ptr(
                (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c">".as_ptr(),
            );
            stringstream::str__const(ret, result);
            return;
        }
        rt::ok!(Self::GetGeneratedTypeName(ret, ((**(this as *const *const Type_vtable)).ConstexprVersion)(this)));
    }

    pub unsafe fn GetDebugType(ret: *mut basic_string<i8>, this: *const Self) {
        if ((**(this as *const *const Type_vtable)).IsSubtypeOf)(this, rt::ok!(TypeOracle::GetSmiType())) {
            <basic_string<i8>>::ctor_0(ret, c"uintptr_t".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if ((**(this as *const *const Type_vtable)).IsSubtypeOf)(this, rt::ok!(TypeOracle::GetTaggedType())) {
            <basic_string<i8>>::ctor_0(ret, c"uintptr_t".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        let mut struct_type: __Cr_optional_15d95<*const StructType> = Self::StructSupertype(this);
        if struct_type.__Cr_to_bool_const_b2e93() {
            rt::local!(result, stringstream);
            stringstream::ctor(result);
            let _result = rt::guard(result);
            op_shl_char_traits_i8_i8_ptr(
                (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"std::tuple<".as_ptr(),
            );
            let mut first = true;
            {
                rt::local!(range_1, vector_const_Type_ptr);
                rt::ok!(LowerType(
                    range_1,
                    *__Cr_optional_15d95::<*const StructType>::__Cr_op_deref_67575(&raw mut struct_type) as *const Self
                ));
                let _range_1 = rt::guard(range_1);
                for field_type in
                    rt::values(vector_const_Type_ptr::begin(range_1).__i_, vector_const_Type_ptr::end(range_1).__i_)
                {
                    if !first {
                        op_shl_char_traits_i8_i8_ptr(
                            (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c", ".as_ptr(),
                        );
                    }
                    first = false;
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        op_shl_i8_char_traits_i8_allocator_i8(
                            (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            {
                                rt::ok!(((**(field_type as *const *const Type_vtable)).GetDebugType)(
                                    t_1.p(),
                                    field_type
                                ));
                                t_1.live()
                            },
                        );
                    }
                }
            }
            op_shl_char_traits_i8_i8_ptr(
                (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c">".as_ptr(),
            );
            stringstream::str__const(ret, result);
            return;
        }
        rt::ok!(Self::GetGeneratedTypeName(ret, ((**(this as *const *const Type_vtable)).ConstexprVersion)(this)));
    }
}

pub static TypeBase_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque8TypeBaseE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeBase_vtable {
    pub destroy: unsafe fn(*mut TypeBase),
    pub delete: unsafe fn(*mut TypeBase),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeBase {
    pub vptr: *const rt::Table,
    pub kind_: TypeBase_Kind,
}

impl rt::Destroy for TypeBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeBase) { TypeBase::dtor(this) }
}

pub static TypeBase_VTABLE: rt::Const<(rt::VTable<TypeBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TypeBase_TYPE_INFO.p(),
    slots: TypeBase_vtable {
        destroy: TypeBase::dtor,
        delete: |p0| unsafe {
            TypeBase::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl TypeBase {
    #[inline]
    pub unsafe fn new_TypeBase_ref(p1: *const Self) -> Self {
        Self { vptr: &raw const TypeBase_VTABLE.0.0.slots as *const rt::Table, kind_: (*p1).kind_ }
    }
}

pub type TypeBase_Kind = i32;
pub mod type_base_kind {
    pub const kTopType: i32 = 0;
    pub const kAbstractType: i32 = 1;
    pub const kBuiltinPointerType: i32 = 2;
    pub const kUnionType: i32 = 3;
    pub const kBitFieldStructType: i32 = 4;
    pub const kStructType: i32 = 5;
    pub const kClassType: i32 = 6;
}

impl TypeBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn IsTopType(this: *const Self) -> bool { Self::kind(this) == type_base_kind::kTopType }

    #[inline]
    pub unsafe fn IsAbstractType(this: *const Self) -> bool { Self::kind(this) == type_base_kind::kAbstractType }

    #[inline]
    pub unsafe fn IsBuiltinPointerType(this: *const Self) -> bool {
        Self::kind(this) == type_base_kind::kBuiltinPointerType
    }

    #[inline]
    pub unsafe fn IsUnionType(this: *const Self) -> bool { Self::kind(this) == type_base_kind::kUnionType }

    #[inline]
    pub unsafe fn IsBitFieldStructType(this: *const Self) -> bool {
        Self::kind(this) == type_base_kind::kBitFieldStructType
    }

    #[inline]
    pub unsafe fn IsStructType(this: *const Self) -> bool { Self::kind(this) == type_base_kind::kStructType }

    #[inline]
    pub unsafe fn IsClassType(this: *const Self) -> bool { Self::kind(this) == type_base_kind::kClassType }

    #[inline]
    pub unsafe fn IsAggregateType(this: *const Self) -> bool { Self::IsStructType(this) || Self::IsClassType(this) }

    #[inline]
    pub unsafe fn new(kind: TypeBase_Kind) -> Self {
        Self { vptr: &raw const TypeBase_VTABLE.0.0.slots as *const rt::Table, kind_: kind }
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> TypeBase_Kind { (*this).kind_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializationKey<T> {
    pub generic: *mut T,
    pub specialized_types: vector_const_Type_ptr,
}

impl<T: Copy> rt::Destroy for SpecializationKey<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpecializationKey<T>) { SpecializationKey::<T>::dtor(this) }
}

impl<T: Copy> SpecializationKey<T> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_const_Type_ptr::__Cr_dtor_29b11(&raw mut (*this).specialized_types); }
}

impl SpecializationKey<GenericType> {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            generic: (*p1).generic,
            specialized_types: vector_const_Type_ptr::__Cr_new_T_8c437(&raw mut (*p1).specialized_types),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).generic = (*p1).generic;
        vector_const_Type_ptr::__Cr_ctor_T_7b1d7(
            &raw mut (*this).specialized_types,
            &raw const (*p1).specialized_types,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeChecker {
    /// The type of the object. This string is not guaranteed to correspond to a
    /// C++ class, but just to a type checker function: for any type "Foo" here,
    /// the function IsFoo must exist.
    pub type_: basic_string<i8>,
    /// If {type} is "MaybeObject", then {weak_ref_to} indicates the corresponding
    /// strong object type. Otherwise, {weak_ref_to} is empty.
    pub weak_ref_to: basic_string<i8>,
}

impl rt::Destroy for TypeChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeChecker) { TypeChecker::dtor(this) }
}

impl TypeChecker {
    #[inline]
    pub unsafe fn torque_ctor_TypeChecker_ref_2256c(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).type_, &raw const (*p1).type_);

        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).weak_ref_to, &raw const (*p1).weak_ref_to);
    }

    #[inline]
    pub unsafe fn torque_ctor_TypeChecker_ref_e8a4b(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).type_, &raw mut (*p1).type_);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).weak_ref_to, &raw mut (*p1).weak_ref_to);
    }

    #[inline]
    pub unsafe fn torque_op_assign_TypeChecker_ref_78b42(this: *mut Self, p1: *const Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).type_, &raw const (*p1).type_);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).weak_ref_to, &raw const (*p1).weak_ref_to);
        this
    }

    #[inline]
    pub unsafe fn torque_op_assign_TypeChecker_ref_2b9f8(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).type_, &raw mut (*p1).type_);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).weak_ref_to, &raw mut (*p1).weak_ref_to);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).weak_ref_to);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).type_);
    }
}

pub static Type_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque4TypeE", TypeBase_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Type {
    pub base: TypeBase,
    /// If {parent_} is not nullptr, then this type is a subtype of {parent_}.
    pub parent_: *const Type,
    pub aliases_: set_string,
    pub id_: usize,
    pub specialized_from_: MaybeSpecializationKey,
    pub constexpr_version_: *const Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Type_vtable {
    pub destroy: unsafe fn(*mut Type),
    pub delete: unsafe fn(*mut Type),
    pub IsSubtypeOf: unsafe fn(*const Type, *const Type) -> bool,
    pub SimpleName: unsafe fn(*mut basic_string<i8>, *const Type),
    pub IsConstexpr: unsafe fn(*const Type) -> bool,
    pub IsTransient: unsafe fn(*const Type) -> bool,
    pub NonConstexprVersion: unsafe fn(*const Type) -> *const Type,
    pub GetConstexprGeneratedTypeName: unsafe fn(*mut basic_string<i8>, *const Type),
    pub GetTypeCheckers: unsafe fn(*mut vector_TypeChecker, *const Type),
    pub GetRuntimeType: unsafe fn(*mut basic_string<i8>, *const Type),
    pub GetDebugType: unsafe fn(*mut basic_string<i8>, *const Type),
    pub SetConstexprVersion: unsafe fn(*const Type, *const Type),
    pub ConstexprVersion: unsafe fn(*const Type) -> *const Type,
    pub AlignmentLog2: unsafe fn(*const Type) -> usize,
    pub ToExplicitString: unsafe fn(*mut basic_string<i8>, *const Type),
    pub GetGeneratedTypeNameImpl: unsafe fn(*mut basic_string<i8>, *const Type),
    pub GetGeneratedTNodeTypeNameImpl: unsafe fn(*mut basic_string<i8>, *const Type),
    pub SimpleNameImpl: unsafe fn(*mut basic_string<i8>, *const Type),
}

impl rt::Destroy for Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut Type) { Type::dtor(this) }
}

pub static Type_VTABLE: rt::Const<(rt::VTable<Type_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Type_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Type_vtable {
        destroy: Type::dtor,
        delete: |p0| unsafe {
            Type::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsSubtypeOf: Type::IsSubtypeOf,
        SimpleName: Type::SimpleName,
        IsConstexpr: Type::IsConstexpr,
        IsTransient: Type::IsTransient,
        NonConstexprVersion: Type::NonConstexprVersion,
        GetConstexprGeneratedTypeName: Type::GetConstexprGeneratedTypeName,
        GetTypeCheckers: Type::GetTypeCheckers,
        GetRuntimeType: Type::GetRuntimeType,
        GetDebugType: Type::GetDebugType,
        SetConstexprVersion: Type::SetConstexprVersion,
        ConstexprVersion: Type::ConstexprVersion,
        AlignmentLog2: Type::AlignmentLog2,
        ToExplicitString: |p0, p1| rt::pure_virtual(),
        GetGeneratedTypeNameImpl: |p0, p1| rt::pure_virtual(),
        GetGeneratedTNodeTypeNameImpl: |p0, p1| rt::pure_virtual(),
        SimpleNameImpl: |p0, p1| rt::pure_virtual(),
    },
},));

impl Type {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Type_VTABLE.0.0.slots as *const rt::Table;
        MaybeSpecializationKey::__Cr_dtor_6a176(&raw mut (*this).specialized_from_);
        set_string::__Cr_dtor_c3e43(&raw mut (*this).aliases_);
        TypeBase::dtor(this as *mut TypeBase);
    }
}

pub type Type_HandleKind = i32;
pub mod type_handle_kind {
    pub const kIndirect: i32 = 0;
    pub const kDirect: i32 = 1;
}

impl Type {
    #[inline]
    pub unsafe fn parent(this: *const Self) -> *const Self { (*this).parent_ }

    #[inline]
    pub unsafe fn IsVoid(this: *const Self) -> bool {
        rt::temp!(t_1, basic_string<i8>);
        Self::IsAbstractName(this, {
            <basic_string<i8>>::ctor_0(t_1.p(), *VOID_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t_1.live()
        })
    }

    #[inline]
    pub unsafe fn IsNever(this: *const Self) -> bool {
        rt::temp!(t_1, basic_string<i8>);
        Self::IsAbstractName(this, {
            <basic_string<i8>>::ctor_0(t_1.p(), *NEVER_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t_1.live()
        })
    }

    #[inline]
    pub unsafe fn IsConstexprBool(this: *const Self) -> bool {
        rt::temp!(t_1, basic_string<i8>);
        Self::IsAbstractName(this, {
            <basic_string<i8>>::ctor_0(t_1.p(), *CONSTEXPR_BOOL_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t_1.live()
        })
    }

    #[inline]
    pub unsafe fn IsVoidOrNever(this: *const Self) -> bool { Self::IsVoid(this) || Self::IsNever(this) }

    #[inline]
    pub unsafe fn IsFloat32(this: *const Self) -> bool {
        rt::temp!(t_1, basic_string<i8>);
        Self::IsAbstractName(this, {
            <basic_string<i8>>::ctor_0(t_1.p(), *FLOAT32_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t_1.live()
        })
    }

    #[inline]
    pub unsafe fn IsFloat64(this: *const Self) -> bool {
        rt::temp!(t_1, basic_string<i8>);
        Self::IsAbstractName(this, {
            <basic_string<i8>>::ctor_0(t_1.p(), *FLOAT64_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t_1.live()
        })
    }

    #[inline]
    pub unsafe fn IsConstexpr(this: *const Self) -> bool {
        if !Self::parent(this).is_null() {}
        false
    }

    #[inline]
    pub unsafe fn IsTransient(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn NonConstexprVersion(this: *const Self) -> *const Self { this }

    #[inline]
    pub unsafe fn GetTypeCheckers(ret: *mut vector_TypeChecker, this: *const Self) { *ret = vector_TypeChecker::new(); }

    #[inline]
    pub unsafe fn AddAlias(this: *const Self, alias: *mut basic_string<i8>) {
        set_string::__Cr_insert_string_ref_7deed(&raw mut (*(this as *mut Self)).aliases_, alias);
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> usize { (*this).id_ }

    #[inline]
    pub unsafe fn GetSpecializedFrom(this: *const Self) -> *const MaybeSpecializationKey {
        &raw const (*this).specialized_from_
    }

    #[inline]
    pub unsafe fn SetConstexprVersion(this: *const Self, type_: *const Self) {
        (*(this as *mut Self)).constexpr_version_ = type_;
    }

    #[inline]
    pub unsafe fn ConstexprVersion(this: *const Self) -> *const Self {
        if !(*(this as *mut Self)).constexpr_version_.is_null() {
            return (*(this as *mut Self)).constexpr_version_;
        }
        if ((**(this as *const *const Type_vtable)).IsConstexpr)(this) {
            return this;
        }
        if !Self::parent(this).is_null() {
            let this_1 = Self::parent(this);
            return ((**(this_1 as *const *const Type_vtable)).ConstexprVersion)(this_1);
        }
        std::ptr::null::<Self>()
    }

    #[inline]
    pub unsafe fn set_parent(this: *mut Self, t: *const Self) { (*this).parent_ = t; }
}

#[inline]
pub unsafe fn hash_value_vector_const_Type_ptr_ref(types: *const vector_const_Type_ptr) -> usize {
    let mut hash: usize = 0;
    for t in rt::values(vector_const_Type_ptr::begin_const(types).__i_, vector_const_Type_ptr::end_const(types).__i_) {
        hash = hash_combine_usize_const_Type_ptr(hash, &raw const t);
    }
    hash
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameAndType {
    pub name: basic_string<i8>,
    pub type_: *const Type,
}

impl rt::Destroy for NameAndType {
    #[inline(always)]
    unsafe fn destroy(this: *mut NameAndType) { NameAndType::dtor(this) }
}

impl NameAndType {
    #[inline]
    pub unsafe fn torque_ctor_NameAndType_ref_67b48(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).name, &raw const (*p1).name);
        (*this).type_ = (*p1).type_;
    }

    #[inline]
    pub unsafe fn torque_ctor_NameAndType_ref_ecfca(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).type_ = (*p1).type_;
    }

    #[inline]
    pub unsafe fn torque_op_assign_NameAndType_ref_d533d(this: *mut Self, p1: *const Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).name, &raw const (*p1).name);
        (*this).type_ = (*p1).type_;
        this
    }

    #[inline]
    pub unsafe fn torque_op_assign_NameAndType_ref_37c8f(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).type_ = (*p1).type_;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Field {
    pub pos: SourcePosition,
    pub aggregate: *const AggregateType,
    pub index: __Cr_optional_15d95<ClassFieldIndexInfo>,
    pub name_and_type: NameAndType,
    /// The byte offset of this field from the beginning of the containing class or
    /// struct. Most structs are never packed together in memory, and are only used
    /// to hold a batch of related CSA TNode values, in which case |offset| is
    /// irrelevant.
    /// The offset may be unknown because the field is after an indexed field or
    /// because we don't support the struct field for on-heap layouts.
    pub offset: __Cr_optional_15d95<usize>,
    pub custom_weak_marking: bool,
    pub const_qualified: bool,
    pub index_is_constant: bool,
    pub synchronization: FieldSynchronization,
}

impl rt::Destroy for Field {
    #[inline(always)]
    unsafe fn destroy(this: *mut Field) { Field::dtor(this) }
}

impl Field {
    #[inline]
    pub unsafe fn torque_ctor_Field_ref_d44ae(this: *mut Self, p1: *const Self) {
        (*this).pos = (*p1).pos;
        (*this).aggregate = (*p1).aggregate;
        (*this).index = (*p1).index;
        NameAndType::torque_ctor_NameAndType_ref_67b48(&raw mut (*this).name_and_type, &raw const (*p1).name_and_type);
        (*this).offset = (*p1).offset;
        (*this).custom_weak_marking = (*p1).custom_weak_marking;
        (*this).const_qualified = (*p1).const_qualified;
        (*this).index_is_constant = (*p1).index_is_constant;
        (*this).synchronization = (*p1).synchronization;
    }

    #[inline]
    pub unsafe fn torque_ctor_Field_ref_95370(this: *mut Self, p1: *mut Self) {
        (*this).pos = (*p1).pos;
        (*this).aggregate = (*p1).aggregate;
        (*this).index = (*p1).index;
        NameAndType::torque_ctor_NameAndType_ref_ecfca(&raw mut (*this).name_and_type, &raw mut (*p1).name_and_type);
        (*this).offset = (*p1).offset;
        (*this).custom_weak_marking = (*p1).custom_weak_marking;
        (*this).const_qualified = (*p1).const_qualified;
        (*this).index_is_constant = (*p1).index_is_constant;
        (*this).synchronization = (*p1).synchronization;
    }

    #[inline]
    pub unsafe fn torque_op_assign_Field_ref_28885(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).pos = (*p1).pos;
        (*this).aggregate = (*p1).aggregate;
        (*this).index = (*p1).index;
        NameAndType::torque_op_assign_NameAndType_ref_d533d(
            &raw mut (*this).name_and_type,
            &raw const (*p1).name_and_type,
        );
        (*this).offset = (*p1).offset;
        (*this).custom_weak_marking = (*p1).custom_weak_marking;
        (*this).const_qualified = (*p1).const_qualified;
        (*this).index_is_constant = (*p1).index_is_constant;
        (*this).synchronization = (*p1).synchronization;
        this
    }

    #[inline]
    pub unsafe fn torque_op_assign_Field_ref_9ba9f(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).pos = (*p1).pos;
        (*this).aggregate = (*p1).aggregate;
        (*this).index = (*p1).index;
        NameAndType::torque_op_assign_NameAndType_ref_37c8f(
            &raw mut (*this).name_and_type,
            &raw mut (*p1).name_and_type,
        );
        (*this).offset = (*p1).offset;
        (*this).custom_weak_marking = (*p1).custom_weak_marking;
        (*this).const_qualified = (*p1).const_qualified;
        (*this).index_is_constant = (*p1).index_is_constant;
        (*this).synchronization = (*p1).synchronization;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NameAndType::dtor(&raw mut (*this).name_and_type); }
}

pub static TopType_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque7TopTypeE",
    Type_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TopType {
    pub base: Type,
    pub reason_: basic_string<i8>,
    pub source_type_: *const Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TopType_vtable {
    pub destroy: unsafe fn(*mut TopType),
    pub delete: unsafe fn(*mut TopType),
    pub IsSubtypeOf: unsafe fn(*const TopType, *const Type) -> bool,
    pub SimpleName: unsafe fn(*mut basic_string<i8>, *const TopType),
    pub IsConstexpr: unsafe fn(*const TopType) -> bool,
    pub IsTransient: unsafe fn(*const TopType) -> bool,
    pub NonConstexprVersion: unsafe fn(*const TopType) -> *const Type,
    pub GetConstexprGeneratedTypeName: unsafe fn(*mut basic_string<i8>, *const TopType),
    pub GetTypeCheckers: unsafe fn(*mut vector_TypeChecker, *const TopType),
    pub GetRuntimeType: unsafe fn(*mut basic_string<i8>, *const TopType),
    pub GetDebugType: unsafe fn(*mut basic_string<i8>, *const TopType),
    pub SetConstexprVersion: unsafe fn(*const TopType, *const Type),
    pub ConstexprVersion: unsafe fn(*const TopType) -> *const Type,
    pub AlignmentLog2: unsafe fn(*const TopType) -> usize,
    pub ToExplicitString: unsafe fn(*mut basic_string<i8>, *const TopType),
    pub GetGeneratedTypeNameImpl: unsafe fn(*mut basic_string<i8>, *const TopType),
    pub GetGeneratedTNodeTypeNameImpl: unsafe fn(*mut basic_string<i8>, *const TopType),
    pub SimpleNameImpl: unsafe fn(*mut basic_string<i8>, *const TopType),
}

pub static TopType_VTABLE: rt::Const<(rt::VTable<TopType_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TopType_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: TopType_vtable {
        destroy: TopType::dtor,
        delete: |p0| unsafe {
            TopType::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsSubtypeOf: |p0, p1| unsafe { Type::IsSubtypeOf(p0 as *const Type, p1) },
        SimpleName: |p0, p1| unsafe { Type::SimpleName(p0, p1 as *const Type) },
        IsConstexpr: |p0| unsafe { Type::IsConstexpr(p0 as *const Type) },
        IsTransient: |p0| unsafe { Type::IsTransient(p0 as *const Type) },
        NonConstexprVersion: |p0| unsafe { Type::NonConstexprVersion(p0 as *const Type) },
        GetConstexprGeneratedTypeName: |p0, p1| unsafe { Type::GetConstexprGeneratedTypeName(p0, p1 as *const Type) },
        GetTypeCheckers: |p0, p1| unsafe { Type::GetTypeCheckers(p0, p1 as *const Type) },
        GetRuntimeType: |p0, p1| unsafe { Type::GetRuntimeType(p0, p1 as *const Type) },
        GetDebugType: |p0, p1| unsafe { Type::GetDebugType(p0, p1 as *const Type) },
        SetConstexprVersion: |p0, p1| unsafe { Type::SetConstexprVersion(p0 as *const Type, p1) },
        ConstexprVersion: |p0| unsafe { Type::ConstexprVersion(p0 as *const Type) },
        AlignmentLog2: |p0| unsafe { Type::AlignmentLog2(p0 as *const Type) },
        ToExplicitString: TopType::ToExplicitString,
        GetGeneratedTypeNameImpl: TopType::GetGeneratedTypeNameImpl,
        GetGeneratedTNodeTypeNameImpl: TopType::GetGeneratedTNodeTypeNameImpl,
        SimpleNameImpl: TopType::SimpleNameImpl,
    },
},));

impl TopType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).reason_);
        Type::dtor(this as *mut Type);
    }

    #[inline]
    pub unsafe fn DynamicCast(declarable: *const TypeBase) -> *const Self {
        if declarable.is_null() {
            return std::ptr::null::<Self>();
        }
        if !TypeBase::IsTopType(declarable) {
            return std::ptr::null::<Self>();
        }
        declarable as *const Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *const TypeBase) -> *const Self { declarable as *const Self }

    #[inline]
    pub unsafe fn GetGeneratedTypeNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn GetGeneratedTNodeTypeNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        rt::ok!(Type::GetGeneratedTNodeTypeName(ret, (*this).source_type_));
    }

    #[inline]
    pub unsafe fn ToExplicitString(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(s, stringstream);
        stringstream::ctor(s);
        let _s = rt::guard(s);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(
                (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                {
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"inaccessible ".as_ptr(), {
                        rt::ok!(Type::ToString(t_2.p(), (*this).source_type_));
                        t_2.live()
                    });
                    t_1.live()
                },
            );
        }
        stringstream::str__const(ret, s);
    }

    #[inline]
    pub unsafe fn source_type(this: *const Self) -> *const Type { (*this).source_type_ }

    #[inline]
    pub unsafe fn reason(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).reason_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, reason: *mut basic_string<i8>, source_type: *const Type) {
        Type::ctor_Kind(
            this as *mut Type,
            type_base_kind::kTopType,
            std::ptr::null::<Type>(),
            &mut rt::scoped(MaybeSpecializationKey::__Cr_new_nullopt_t_77985(nullopt)).0,
        );

        (*this).base.base.vptr = &raw const TopType_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).reason_, reason);
        (*this).source_type_ = source_type;
    }

    #[inline]
    pub unsafe fn SimpleNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::ctor_0(ret, c"TopType".as_ptr(), rt::zeroed!(allocator<i8>));
    }
}

pub static AbstractType_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque12AbstractTypeE", Type_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractType {
    pub base: Type,
    pub flags_: Flags<i32>,
    pub name_: basic_string<i8>,
    pub generated_type_: basic_string<i8>,
    pub non_constexpr_version_: *const Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractType_vtable {
    pub destroy: unsafe fn(*mut AbstractType),
    pub delete: unsafe fn(*mut AbstractType),
    pub IsSubtypeOf: unsafe fn(*const AbstractType, *const Type) -> bool,
    pub SimpleName: unsafe fn(*mut basic_string<i8>, *const AbstractType),
    pub IsConstexpr: unsafe fn(*const AbstractType) -> bool,
    pub IsTransient: unsafe fn(*const AbstractType) -> bool,
    pub NonConstexprVersion: unsafe fn(*const AbstractType) -> *const Type,
    pub GetConstexprGeneratedTypeName: unsafe fn(*mut basic_string<i8>, *const AbstractType),
    pub GetTypeCheckers: unsafe fn(*mut vector_TypeChecker, *const AbstractType),
    pub GetRuntimeType: unsafe fn(*mut basic_string<i8>, *const AbstractType),
    pub GetDebugType: unsafe fn(*mut basic_string<i8>, *const AbstractType),
    pub SetConstexprVersion: unsafe fn(*const AbstractType, *const Type),
    pub ConstexprVersion: unsafe fn(*const AbstractType) -> *const Type,
    pub AlignmentLog2: unsafe fn(*const AbstractType) -> usize,
    pub ToExplicitString: unsafe fn(*mut basic_string<i8>, *const AbstractType),
    pub GetGeneratedTypeNameImpl: unsafe fn(*mut basic_string<i8>, *const AbstractType),
    pub GetGeneratedTNodeTypeNameImpl: unsafe fn(*mut basic_string<i8>, *const AbstractType),
    pub SimpleNameImpl: unsafe fn(*mut basic_string<i8>, *const AbstractType),
}

pub static AbstractType_VTABLE: rt::Const<(rt::VTable<AbstractType_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: AbstractType_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: AbstractType_vtable {
        destroy: AbstractType::dtor,
        delete: |p0| unsafe {
            AbstractType::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsSubtypeOf: |p0, p1| unsafe { Type::IsSubtypeOf(p0 as *const Type, p1) },
        SimpleName: |p0, p1| unsafe { Type::SimpleName(p0, p1 as *const Type) },
        IsConstexpr: AbstractType::IsConstexpr,
        IsTransient: AbstractType::IsTransient,
        NonConstexprVersion: AbstractType::NonConstexprVersion,
        GetConstexprGeneratedTypeName: |p0, p1| unsafe { Type::GetConstexprGeneratedTypeName(p0, p1 as *const Type) },
        GetTypeCheckers: AbstractType::GetTypeCheckers,
        GetRuntimeType: |p0, p1| unsafe { Type::GetRuntimeType(p0, p1 as *const Type) },
        GetDebugType: |p0, p1| unsafe { Type::GetDebugType(p0, p1 as *const Type) },
        SetConstexprVersion: |p0, p1| unsafe { Type::SetConstexprVersion(p0 as *const Type, p1) },
        ConstexprVersion: |p0| unsafe { Type::ConstexprVersion(p0 as *const Type) },
        AlignmentLog2: AbstractType::AlignmentLog2,
        ToExplicitString: AbstractType::ToExplicitString,
        GetGeneratedTypeNameImpl: AbstractType::GetGeneratedTypeNameImpl,
        GetGeneratedTNodeTypeNameImpl: AbstractType::GetGeneratedTNodeTypeNameImpl,
        SimpleNameImpl: AbstractType::SimpleNameImpl,
    },
},));

impl AbstractType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).generated_type_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name_);
        Type::dtor(this as *mut Type);
    }

    #[inline]
    pub unsafe fn cast(declarable: *const TypeBase) -> *const Self { declarable as *const Self }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).name_ }

    #[inline]
    pub unsafe fn ToExplicitString(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, Self::name(this));
    }

    #[inline]
    pub unsafe fn IsConstexpr(this: *const Self) -> bool {
        let is_constexpr = base_op_and_T_T_10d27((*this).flags_, abstract_type_flag::kConstexpr).to_i32() != 0;
        is_constexpr
    }

    #[inline]
    pub unsafe fn NonConstexprVersion(this: *const Self) -> *const Type {
        if !(*this).non_constexpr_version_.is_null() {
            return (*this).non_constexpr_version_;
        }
        if !Self::IsConstexpr(this) {
            return this as *const Type;
        }
        if !Type::parent(this as *const Type).is_null() {
            let this_1 = Type::parent(this as *const Type);
            return ((**(this_1 as *const *const Type_vtable)).NonConstexprVersion)(this_1);
        }
        std::ptr::null::<Type>()
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        parent: *const Type,
        flags: Flags<i32>,
        name: *const basic_string<i8>,
        generated_type: *const basic_string<i8>,
        non_constexpr_version: *const Type,
        specialized_from: *mut MaybeSpecializationKey,
    ) {
        {
            rt::temp!(t_1, MaybeSpecializationKey);
            Type::ctor_Kind(this as *mut Type, type_base_kind::kAbstractType, parent, {
                MaybeSpecializationKey::ctor_MaybeSpecializationKey_ref(t_1.p(), specialized_from);
                t_1.live()
            });
        }

        (*this).base.base.vptr = &raw const AbstractType_VTABLE.0.0.slots as *const rt::Table;
        (*this).flags_ = flags;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).name_, name);

        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).generated_type_, generated_type);
        (*this).non_constexpr_version_ = non_constexpr_version;
        if !parent.is_null() {}
    }

    #[inline]
    pub unsafe fn SimpleNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        if Self::IsConstexpr(this) {
            let non_constexpr_version: *const Type = Self::NonConstexprVersion(this);
            if non_constexpr_version.is_null() {
                {
                    ReportError_i8_array_ref_AbstractType_ref(
                        rt::literal(b"Cannot find non-constexpr type corresponding to \0"),
                        this,
                    );
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_3740(ret, c"constexpr_".as_ptr(), {
                    rt::ok!(Type::SimpleName(t_1.p(), non_constexpr_version));
                    t_1.live()
                });
            }
            return;
        }
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, Self::name(this));
    }

    #[inline]
    pub unsafe fn IsTransient(this: *const Self) -> bool {
        base_op_and_T_T_10d27((*this).flags_, abstract_type_flag::kTransient).to_i32() != 0
    }

    #[inline]
    pub unsafe fn UseParentTypeChecker(this: *const Self) -> bool {
        base_op_and_T_T_10d27((*this).flags_, abstract_type_flag::kUseParentTypeChecker).to_i32() != 0
    }
}

pub static BuiltinPointerType_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque18BuiltinPointerTypeE", Type_TYPE_INFO.p() as *const rt::TypeInfo),
);

/// For now, builtin pointers are restricted to Torque-defined builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinPointerType {
    pub base: Type,
    pub parameter_types_: vector_const_Type_ptr,
    pub return_type_: *const Type,
    pub function_pointer_type_id_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinPointerType_vtable {
    pub destroy: unsafe fn(*mut BuiltinPointerType),
    pub delete: unsafe fn(*mut BuiltinPointerType),
    pub IsSubtypeOf: unsafe fn(*const BuiltinPointerType, *const Type) -> bool,
    pub SimpleName: unsafe fn(*mut basic_string<i8>, *const BuiltinPointerType),
    pub IsConstexpr: unsafe fn(*const BuiltinPointerType) -> bool,
    pub IsTransient: unsafe fn(*const BuiltinPointerType) -> bool,
    pub NonConstexprVersion: unsafe fn(*const BuiltinPointerType) -> *const Type,
    pub GetConstexprGeneratedTypeName: unsafe fn(*mut basic_string<i8>, *const BuiltinPointerType),
    pub GetTypeCheckers: unsafe fn(*mut vector_TypeChecker, *const BuiltinPointerType),
    pub GetRuntimeType: unsafe fn(*mut basic_string<i8>, *const BuiltinPointerType),
    pub GetDebugType: unsafe fn(*mut basic_string<i8>, *const BuiltinPointerType),
    pub SetConstexprVersion: unsafe fn(*const BuiltinPointerType, *const Type),
    pub ConstexprVersion: unsafe fn(*const BuiltinPointerType) -> *const Type,
    pub AlignmentLog2: unsafe fn(*const BuiltinPointerType) -> usize,
    pub ToExplicitString: unsafe fn(*mut basic_string<i8>, *const BuiltinPointerType),
    pub GetGeneratedTypeNameImpl: unsafe fn(*mut basic_string<i8>, *const BuiltinPointerType),
    pub GetGeneratedTNodeTypeNameImpl: unsafe fn(*mut basic_string<i8>, *const BuiltinPointerType),
    pub SimpleNameImpl: unsafe fn(*mut basic_string<i8>, *const BuiltinPointerType),
}

impl rt::Destroy for BuiltinPointerType {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinPointerType) { BuiltinPointerType::dtor(this) }
}

pub static BuiltinPointerType_VTABLE: rt::Const<(rt::VTable<BuiltinPointerType_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: BuiltinPointerType_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: BuiltinPointerType_vtable {
            destroy: BuiltinPointerType::dtor,
            delete: |p0| unsafe {
                BuiltinPointerType::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsSubtypeOf: |p0, p1| unsafe { Type::IsSubtypeOf(p0 as *const Type, p1) },
            SimpleName: |p0, p1| unsafe { Type::SimpleName(p0, p1 as *const Type) },
            IsConstexpr: |p0| unsafe { Type::IsConstexpr(p0 as *const Type) },
            IsTransient: |p0| unsafe { Type::IsTransient(p0 as *const Type) },
            NonConstexprVersion: |p0| unsafe { Type::NonConstexprVersion(p0 as *const Type) },
            GetConstexprGeneratedTypeName: |p0, p1| unsafe {
                Type::GetConstexprGeneratedTypeName(p0, p1 as *const Type)
            },
            GetTypeCheckers: BuiltinPointerType::GetTypeCheckers,
            GetRuntimeType: |p0, p1| unsafe { Type::GetRuntimeType(p0, p1 as *const Type) },
            GetDebugType: |p0, p1| unsafe { Type::GetDebugType(p0, p1 as *const Type) },
            SetConstexprVersion: |p0, p1| unsafe { Type::SetConstexprVersion(p0 as *const Type, p1) },
            ConstexprVersion: |p0| unsafe { Type::ConstexprVersion(p0 as *const Type) },
            AlignmentLog2: |p0| unsafe { Type::AlignmentLog2(p0 as *const Type) },
            ToExplicitString: BuiltinPointerType::ToExplicitString,
            GetGeneratedTypeNameImpl: BuiltinPointerType::GetGeneratedTypeNameImpl,
            GetGeneratedTNodeTypeNameImpl: BuiltinPointerType::GetGeneratedTNodeTypeNameImpl,
            SimpleNameImpl: BuiltinPointerType::SimpleNameImpl,
        },
    },));

impl BuiltinPointerType {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Type::ctor(this as *mut Type, &raw const (*p1).base);

        (*this).base.base.vptr = &raw const BuiltinPointerType_VTABLE.0.0.slots as *const rt::Table;
        vector_const_Type_ptr::__Cr_ctor_T_7b1d7(&raw mut (*this).parameter_types_, &raw const (*p1).parameter_types_);
        (*this).return_type_ = (*p1).return_type_;
        (*this).function_pointer_type_id_ = (*p1).function_pointer_type_id_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_const_Type_ptr::__Cr_dtor_29b11(&raw mut (*this).parameter_types_);
        Type::dtor(this as *mut Type);
    }

    #[inline]
    pub unsafe fn DynamicCast(declarable: *const TypeBase) -> *const Self {
        if declarable.is_null() {
            return std::ptr::null::<Self>();
        }
        if !TypeBase::IsBuiltinPointerType(declarable) {
            return std::ptr::null::<Self>();
        }
        declarable as *const Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *const TypeBase) -> *const Self { declarable as *const Self }

    #[inline]
    pub unsafe fn GetGeneratedTypeNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        rt::ok!(Type::GetGeneratedTypeName(ret, Type::parent(this as *const Type)));
    }

    #[inline]
    pub unsafe fn GetGeneratedTNodeTypeNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        rt::ok!(Type::GetGeneratedTNodeTypeName(ret, Type::parent(this as *const Type)));
    }

    #[inline]
    pub unsafe fn parameter_types(this: *const Self) -> *const vector_const_Type_ptr {
        &raw const (*this).parameter_types_
    }

    #[inline]
    pub unsafe fn return_type(this: *const Self) -> *const Type { (*this).return_type_ }
}

#[inline]
pub unsafe fn hash_value_BuiltinPointerType_ref(p: *const BuiltinPointerType) -> usize {
    let mut result: usize = base_hash_value_T_275_ea9b3::<Type>((*p).return_type_);
    for parameter in rt::values(
        vector_const_Type_ptr::begin_const(&raw const (*p).parameter_types_).__i_,
        vector_const_Type_ptr::end_const(&raw const (*p).parameter_types_).__i_,
    ) {
        result = hash_combine_usize_const_Type_ptr(result, &raw const parameter);
    }
    result
}

impl BuiltinPointerType {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        op_eq_const_Type_ptr_2185(&raw const (*this).parameter_types_, &raw const (*other).parameter_types_)
            && (*this).return_type_ == (*other).return_type_
    }

    #[inline]
    pub unsafe fn function_pointer_type_id(this: *const Self) -> usize { (*this).function_pointer_type_id_ }

    #[inline]
    pub unsafe fn GetTypeCheckers(ret: *mut vector_TypeChecker, this: *const Self) {
        {
            rt::temp!(t_1, [TypeChecker; 1]);
            vector_TypeChecker::ctor_initializer_list_TypeChecker(
                ret,
                initializer_list::<TypeChecker> {
                    __begin_: {
                        let a_2 = t_1.p() as *mut TypeChecker;
                        {
                            <basic_string<i8>>::ctor_0(
                                &raw mut (*a_2).type_,
                                c"Smi".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );

                            <basic_string<i8>>::ctor_0(
                                &raw mut (*a_2).weak_ref_to,
                                rt::EMPTY.as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                        }
                        t_1.live()
                    } as *const TypeChecker,
                    __size_: 1,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor_Type_ptr(
        this: *mut Self,
        parent: *const Type,
        parameter_types: *mut vector_const_Type_ptr,
        return_type: *const Type,
        function_pointer_type_id: usize,
    ) {
        Type::ctor_Kind(
            this as *mut Type,
            type_base_kind::kBuiltinPointerType,
            parent,
            &mut rt::scoped(MaybeSpecializationKey::__Cr_new_nullopt_t_77985(nullopt)).0,
        );

        (*this).base.base.vptr = &raw const BuiltinPointerType_VTABLE.0.0.slots as *const rt::Table;
        vector_const_Type_ptr::__Cr_ctor_T_7b1d7(&raw mut (*this).parameter_types_, parameter_types);
        (*this).return_type_ = return_type;
        (*this).function_pointer_type_id_ = function_pointer_type_id;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeLess {
    pub _empty: u8,
}

impl TypeLess {
    #[inline]
    pub unsafe fn call(self, a: *const Type, b: *const Type) -> bool { op_lt(a, b) }
}

pub static UnionType_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque9UnionTypeE",
    Type_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionType {
    pub base: Type,
    pub types_: set_const_Type_ptr_TypeLess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionType_vtable {
    pub destroy: unsafe fn(*mut UnionType),
    pub delete: unsafe fn(*mut UnionType),
    pub IsSubtypeOf: unsafe fn(*const UnionType, *const Type) -> bool,
    pub SimpleName: unsafe fn(*mut basic_string<i8>, *const UnionType),
    pub IsConstexpr: unsafe fn(*const UnionType) -> bool,
    pub IsTransient: unsafe fn(*const UnionType) -> bool,
    pub NonConstexprVersion: unsafe fn(*const UnionType) -> *const Type,
    pub GetConstexprGeneratedTypeName: unsafe fn(*mut basic_string<i8>, *const UnionType),
    pub GetTypeCheckers: unsafe fn(*mut vector_TypeChecker, *const UnionType),
    pub GetRuntimeType: unsafe fn(*mut basic_string<i8>, *const UnionType),
    pub GetDebugType: unsafe fn(*mut basic_string<i8>, *const UnionType),
    pub SetConstexprVersion: unsafe fn(*const UnionType, *const Type),
    pub ConstexprVersion: unsafe fn(*const UnionType) -> *const Type,
    pub AlignmentLog2: unsafe fn(*const UnionType) -> usize,
    pub ToExplicitString: unsafe fn(*mut basic_string<i8>, *const UnionType),
    pub GetGeneratedTypeNameImpl: unsafe fn(*mut basic_string<i8>, *const UnionType),
    pub GetGeneratedTNodeTypeNameImpl: unsafe fn(*mut basic_string<i8>, *const UnionType),
    pub SimpleNameImpl: unsafe fn(*mut basic_string<i8>, *const UnionType),
}

impl rt::Destroy for UnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnionType) { UnionType::dtor(this) }
}

pub static UnionType_VTABLE: rt::Const<(rt::VTable<UnionType_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: UnionType_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: UnionType_vtable {
        destroy: UnionType::dtor,
        delete: |p0| unsafe {
            UnionType::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsSubtypeOf: UnionType::IsSubtypeOf,
        SimpleName: |p0, p1| unsafe { Type::SimpleName(p0, p1 as *const Type) },
        IsConstexpr: UnionType::IsConstexpr,
        IsTransient: UnionType::IsTransient,
        NonConstexprVersion: UnionType::NonConstexprVersion,
        GetConstexprGeneratedTypeName: UnionType::GetConstexprGeneratedTypeName,
        GetTypeCheckers: UnionType::GetTypeCheckers,
        GetRuntimeType: UnionType::GetRuntimeType,
        GetDebugType: UnionType::GetDebugType,
        SetConstexprVersion: |p0, p1| unsafe { Type::SetConstexprVersion(p0 as *const Type, p1) },
        ConstexprVersion: |p0| unsafe { Type::ConstexprVersion(p0 as *const Type) },
        AlignmentLog2: |p0| unsafe { Type::AlignmentLog2(p0 as *const Type) },
        ToExplicitString: UnionType::ToExplicitString,
        GetGeneratedTypeNameImpl: UnionType::GetGeneratedTypeNameImpl,
        GetGeneratedTNodeTypeNameImpl: UnionType::GetGeneratedTNodeTypeNameImpl,
        SimpleNameImpl: UnionType::SimpleNameImpl,
    },
},));

impl UnionType {
    #[inline]
    pub unsafe fn torque_ctor_UnionType_ref_076ce(this: *mut Self, p1: *const Self) {
        Type::ctor(this as *mut Type, p1 as *const Type);

        (*this).base.base.vptr = &raw const UnionType_VTABLE.0.0.slots as *const rt::Table;
        set_const_Type_ptr_TypeLess::ctor_set_const_Type_ptr_TypeLess_ref(
            &raw mut (*this).types_,
            &raw const (*p1).types_,
        );
    }

    #[inline]
    pub unsafe fn torque_ctor_UnionType_ref_f2be1(this: *mut Self, p1: *mut Self) {
        Type::ctor(this as *mut Type, &raw const (*p1).base);
        (*this).base.base.vptr = &raw const UnionType_VTABLE.0.0.slots as *const rt::Table;
        set_const_Type_ptr_TypeLess::ctor_T(&raw mut (*this).types_, &raw mut (*p1).types_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        set_const_Type_ptr_TypeLess::__Cr_dtor_335df(&raw mut (*this).types_);
        Type::dtor(this as *mut Type);
    }

    #[inline]
    pub unsafe fn DynamicCast(declarable: *const TypeBase) -> *const Self {
        if declarable.is_null() {
            return std::ptr::null::<Self>();
        }
        if !TypeBase::IsUnionType(declarable) {
            return std::ptr::null::<Self>();
        }
        declarable as *const Self
    }

    #[inline]
    pub unsafe fn GetGeneratedTypeNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"TNode<".as_ptr(), {
                        rt::ok!(Type::GetGeneratedTNodeTypeName(t_2.p(), this as *const Type));
                        t_2.live()
                    });
                    t_1.live()
                },
                c">".as_ptr(),
            );
        }
    }
}

#[inline]
pub unsafe fn hash_value(p: *const UnionType) -> usize {
    let mut result: usize = 0;
    let mut begin_1: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_begin_const_c3da7::<
        __Cr___tree_node_c55ed<*const Type, *const Type>,
    >(&raw const (*p).types_);
    let end_1: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_end_const_3a711::<
        __Cr___tree_node_c55ed<*const Type, *const Type>,
    >(&raw const (*p).types_);
    while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(begin_1, end_1) {
        let t = *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const begin_1);
        result = hash_combine_usize_const_Type_ptr(result, &raw const t);
        __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut begin_1);
    }
    result
}

impl UnionType {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        op_eq_const_Type_ptr_2b8f(&raw const (*this).types_, &raw const (*other).types_)
    }

    #[inline]
    pub unsafe fn GetSingleMember(this: *const Self) -> __Cr_optional_15d95<*const Type> {
        if set_const_Type_ptr_TypeLess::__Cr_size_const_35003(&raw const (*this).types_) == 1 {
            return __Cr_optional_15d95::<*const Type>::__Cr_new_T_389_124fd(
                *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(
                    &set_const_Type_ptr_TypeLess::__Cr_begin_const_c3da7::<
                        __Cr___tree_node_c55ed<*const Type, *const Type>,
                    >(&raw const (*this).types_),
                ),
            );
        }
        __Cr_optional_15d95::<*const Type>::__Cr_new_nullopt_t_f9edb(nullopt)
    }

    #[inline]
    pub unsafe fn IsSubtypeOf(this: *const Self, other: *const Type) -> bool {
        let mut begin_1: __tree_const_iterator_const_Type_ptr_01d5 =
            set_const_Type_ptr_TypeLess::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*const Type, *const Type>>(
                &raw const (*this).types_,
            );
        let end_1: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_end_const_3a711::<
            __Cr___tree_node_c55ed<*const Type, *const Type>,
        >(&raw const (*this).types_);
        while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(begin_1, end_1) {
            let member = *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            if !((**(member as *const *const Type_vtable)).IsSubtypeOf)(member, other) {
                return false;
            }
            __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut begin_1);
        }
        true
    }

    #[inline]
    pub unsafe fn IsSupertypeOf(this: *const Self, other: *const Type) -> bool {
        let mut begin_1: __tree_const_iterator_const_Type_ptr_01d5 =
            set_const_Type_ptr_TypeLess::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*const Type, *const Type>>(
                &raw const (*this).types_,
            );
        let end_1: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_end_const_3a711::<
            __Cr___tree_node_c55ed<*const Type, *const Type>,
        >(&raw const (*this).types_);
        while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(begin_1, end_1) {
            let member = *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            if ((**(other as *const *const Type_vtable)).IsSubtypeOf)(other, member) {
                return true;
            }
            __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn IsTransient(this: *const Self) -> bool {
        let mut begin_1: __tree_const_iterator_const_Type_ptr_01d5 =
            set_const_Type_ptr_TypeLess::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*const Type, *const Type>>(
                &raw const (*this).types_,
            );
        let end_1: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_end_const_3a711::<
            __Cr___tree_node_c55ed<*const Type, *const Type>,
        >(&raw const (*this).types_);
        while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(begin_1, end_1) {
            let member = *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            if ((**(member as *const *const Type_vtable)).IsTransient)(member) {
                return true;
            }
            __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn IsConstexpr(this: *const Self) -> bool {
        let this_1 = Type::parent(this as *const Type);
        ((**(this_1 as *const *const Type_vtable)).IsConstexpr)(this_1)
    }

    #[inline]
    pub unsafe fn NonConstexprVersion(this: *const Self) -> *const Type {
        if !Self::IsConstexpr(this) {
            return this as *const Type;
        }
        let this_1 = Type::parent(this as *const Type);
        ((**(this_1 as *const *const Type_vtable)).NonConstexprVersion)(this_1)
    }

    #[inline]
    pub unsafe fn Extend(this: *mut Self, mut t: *const Type) {
        let union_type: *const Self = Self::DynamicCast(t as *const TypeBase);
        if !union_type.is_null() {
            let mut begin_1: __tree_const_iterator_const_Type_ptr_01d5 =
                set_const_Type_ptr_TypeLess::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*const Type, *const Type>>(
                    &raw const (*union_type).types_,
                );
            let end_1: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_end_const_3a711::<
                __Cr___tree_node_c55ed<*const Type, *const Type>,
            >(&raw const (*union_type).types_);
            while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(begin_1, end_1)
            {
                let member = *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const begin_1);
                rt::ok!(Self::Extend(this, member));
                __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut begin_1);
            }
        } else {
            if ((**(t as *const *const Type_vtable)).IsSubtypeOf)(t, this as *const Type) {
                return;
            }
            Type::set_parent(this as *mut Type, rt::ok!(Type::CommonSupertype(Type::parent(this as *const Type), t)));
            EraseIf_7d0e(&raw mut (*this).types_, UnionType_Extend_Lambda { t: &raw mut t });
            set_const_Type_ptr_TypeLess::__Cr_insert_Type_ptr_ref_b53f6(&raw mut (*this).types_, &raw const t);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionType_Extend_Lambda {
    pub t: *mut *const Type,
}

impl UnionType_Extend_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, member: *const Type) -> bool {
        ((**(member as *const *const Type_vtable)).IsSubtypeOf)(member, *(*this).t)
    }
}

impl UnionType {
    #[inline]
    pub unsafe fn FromType(ret: *mut Self, t: *const Type) {
        let union_type: *const Self = Self::DynamicCast(t as *const TypeBase);
        if !union_type.is_null() {
            Self::torque_ctor_UnionType_ref_076ce(ret, union_type);
        } else {
            Self::ctor(ret, t);
        }
    }

    #[inline]
    pub unsafe fn GetTypeCheckers(ret: *mut vector_TypeChecker, this: *const Self) {
        *ret = vector_TypeChecker::new();
        let _result = rt::guard(ret);
        let mut begin_1: __tree_const_iterator_const_Type_ptr_01d5 =
            set_const_Type_ptr_TypeLess::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<*const Type, *const Type>>(
                &raw const (*this).types_,
            );
        let end_1: __tree_const_iterator_const_Type_ptr_01d5 = set_const_Type_ptr_TypeLess::__Cr_end_const_3a711::<
            __Cr___tree_node_c55ed<*const Type, *const Type>,
        >(&raw const (*this).types_);
        while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(begin_1, end_1) {
            {
                let member = *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const begin_1);
                let mut sub_result = rt::room!(vector_TypeChecker);
                ((**(member as *const *const Type_vtable)).GetTypeCheckers)(&raw mut sub_result, member);
                let _sub_result = rt::guard(&raw mut sub_result);
                vector_TypeChecker::insert___wrap_iter_TypeChecker_ptr_0(
                    ret,
                    __wrap_iter::<*const TypeChecker>::new_T_56(vector_TypeChecker::end(ret)),
                    vector_TypeChecker::begin(&raw mut sub_result),
                    vector_TypeChecker::end(&raw mut sub_result),
                );
            }
            __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, t: *const Type) {
        Type::ctor_Kind(
            this as *mut Type,
            type_base_kind::kUnionType,
            t,
            &mut rt::scoped(MaybeSpecializationKey::__Cr_new_nullopt_t_77985(nullopt)).0,
        );

        (*this).base.base.vptr = &raw const UnionType_VTABLE.0.0.slots as *const rt::Table;
        set_const_Type_ptr_TypeLess::ctor_initializer_list_const_Type_ptr(
            &raw mut (*this).types_,
            initializer_list::<*const Type> {
                __begin_: &[t] as *const [*const Type; 1] as *const *const Type,
                __size_: 1,
            },
            rt::zeroed!(TypeLess),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField {
    pub pos: SourcePosition,
    pub name_and_type: NameAndType,
    pub offset: i32,
    pub num_bits: i32,
}

impl rt::Destroy for BitField {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitField) { BitField::dtor(this) }
}

impl BitField {
    #[inline]
    pub unsafe fn torque_ctor_BitField_ref_107a4(this: *mut Self, p1: *const Self) {
        (*this).pos = (*p1).pos;
        NameAndType::torque_ctor_NameAndType_ref_67b48(&raw mut (*this).name_and_type, &raw const (*p1).name_and_type);
        (*this).offset = (*p1).offset;
        (*this).num_bits = (*p1).num_bits;
    }

    #[inline]
    pub unsafe fn torque_ctor_BitField_ref_aa5a1(this: *mut Self, p1: *mut Self) {
        (*this).pos = (*p1).pos;
        NameAndType::torque_ctor_NameAndType_ref_ecfca(&raw mut (*this).name_and_type, &raw mut (*p1).name_and_type);
        (*this).offset = (*p1).offset;
        (*this).num_bits = (*p1).num_bits;
    }

    #[inline]
    pub unsafe fn torque_op_assign_BitField_ref_884bd(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).pos = (*p1).pos;
        NameAndType::torque_op_assign_NameAndType_ref_d533d(
            &raw mut (*this).name_and_type,
            &raw const (*p1).name_and_type,
        );
        (*this).offset = (*p1).offset;
        (*this).num_bits = (*p1).num_bits;
        this
    }

    #[inline]
    pub unsafe fn torque_op_assign_BitField_ref_30d96(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).pos = (*p1).pos;
        NameAndType::torque_op_assign_NameAndType_ref_37c8f(
            &raw mut (*this).name_and_type,
            &raw mut (*p1).name_and_type,
        );
        (*this).offset = (*p1).offset;
        (*this).num_bits = (*p1).num_bits;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NameAndType::dtor(&raw mut (*this).name_and_type); }
}

pub static BitFieldStructType_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque18BitFieldStructTypeE", Type_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldStructType {
    pub base: Type,
    pub namespace_: *mut Namespace,
    pub decl_: *const BitFieldStructDeclaration,
    pub fields_: vector_BitField,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldStructType_vtable {
    pub destroy: unsafe fn(*mut BitFieldStructType),
    pub delete: unsafe fn(*mut BitFieldStructType),
    pub IsSubtypeOf: unsafe fn(*const BitFieldStructType, *const Type) -> bool,
    pub SimpleName: unsafe fn(*mut basic_string<i8>, *const BitFieldStructType),
    pub IsConstexpr: unsafe fn(*const BitFieldStructType) -> bool,
    pub IsTransient: unsafe fn(*const BitFieldStructType) -> bool,
    pub NonConstexprVersion: unsafe fn(*const BitFieldStructType) -> *const Type,
    pub GetConstexprGeneratedTypeName: unsafe fn(*mut basic_string<i8>, *const BitFieldStructType),
    pub GetTypeCheckers: unsafe fn(*mut vector_TypeChecker, *const BitFieldStructType),
    pub GetRuntimeType: unsafe fn(*mut basic_string<i8>, *const BitFieldStructType),
    pub GetDebugType: unsafe fn(*mut basic_string<i8>, *const BitFieldStructType),
    pub SetConstexprVersion: unsafe fn(*const BitFieldStructType, *const Type),
    pub ConstexprVersion: unsafe fn(*const BitFieldStructType) -> *const Type,
    pub AlignmentLog2: unsafe fn(*const BitFieldStructType) -> usize,
    pub ToExplicitString: unsafe fn(*mut basic_string<i8>, *const BitFieldStructType),
    pub GetGeneratedTypeNameImpl: unsafe fn(*mut basic_string<i8>, *const BitFieldStructType),
    pub GetGeneratedTNodeTypeNameImpl: unsafe fn(*mut basic_string<i8>, *const BitFieldStructType),
    pub SimpleNameImpl: unsafe fn(*mut basic_string<i8>, *const BitFieldStructType),
}

pub static BitFieldStructType_VTABLE: rt::Const<(rt::VTable<BitFieldStructType_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: BitFieldStructType_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: BitFieldStructType_vtable {
            destroy: BitFieldStructType::dtor,
            delete: |p0| unsafe {
                BitFieldStructType::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsSubtypeOf: |p0, p1| unsafe { Type::IsSubtypeOf(p0 as *const Type, p1) },
            SimpleName: |p0, p1| unsafe { Type::SimpleName(p0, p1 as *const Type) },
            IsConstexpr: |p0| unsafe { Type::IsConstexpr(p0 as *const Type) },
            IsTransient: |p0| unsafe { Type::IsTransient(p0 as *const Type) },
            NonConstexprVersion: |p0| unsafe { Type::NonConstexprVersion(p0 as *const Type) },
            GetConstexprGeneratedTypeName: |p0, p1| unsafe {
                Type::GetConstexprGeneratedTypeName(p0, p1 as *const Type)
            },
            GetTypeCheckers: BitFieldStructType::GetTypeCheckers,
            GetRuntimeType: |p0, p1| unsafe { Type::GetRuntimeType(p0, p1 as *const Type) },
            GetDebugType: |p0, p1| unsafe { Type::GetDebugType(p0, p1 as *const Type) },
            SetConstexprVersion: BitFieldStructType::SetConstexprVersion,
            ConstexprVersion: BitFieldStructType::ConstexprVersion,
            AlignmentLog2: |p0| unsafe { Type::AlignmentLog2(p0 as *const Type) },
            ToExplicitString: BitFieldStructType::ToExplicitString,
            GetGeneratedTypeNameImpl: BitFieldStructType::GetGeneratedTypeNameImpl,
            GetGeneratedTNodeTypeNameImpl: BitFieldStructType::GetGeneratedTNodeTypeNameImpl,
            SimpleNameImpl: BitFieldStructType::SimpleNameImpl,
        },
    },));

impl BitFieldStructType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_BitField::__Cr_dtor_a484e(&raw mut (*this).fields_);
        Type::dtor(this as *mut Type);
    }

    #[inline]
    pub unsafe fn DynamicCast(declarable: *const TypeBase) -> *const Self {
        if declarable.is_null() {
            return std::ptr::null::<Self>();
        }
        if !TypeBase::IsBitFieldStructType(declarable) {
            return std::ptr::null::<Self>();
        }
        declarable as *const Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *const TypeBase) -> *const Self { declarable as *const Self }

    #[inline]
    pub unsafe fn GetGeneratedTypeNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        rt::ok!(Type::GetGeneratedTypeName(ret, Type::parent(this as *const Type)));
    }

    #[inline]
    pub unsafe fn GetGeneratedTNodeTypeNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        rt::ok!(Type::GetGeneratedTNodeTypeName(ret, Type::parent(this as *const Type)));
    }

    #[inline]
    pub unsafe fn GetTypeCheckers(ret: *mut vector_TypeChecker, this: *const Self) {
        let this_1 = Type::parent(this as *const Type);
        ((**(this_1 as *const *const Type_vtable)).GetTypeCheckers)(ret, this_1);
    }

    #[inline]
    pub unsafe fn SetConstexprVersion(this: *const Self, p1: *const Type) { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn ConstexprVersion(this: *const Self) -> *const Type {
        let this_1 = Type::parent(this as *const Type);
        ((**(this_1 as *const *const Type_vtable)).ConstexprVersion)(this_1)
    }

    #[inline]
    pub unsafe fn RegisterField(this: *mut Self, field: *mut BitField) {
        vector_BitField::push_back_BitField_ref(&raw mut (*this).fields_, field);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const basic_string<i8> { &raw const (*(*(*this).decl_).base.name).value }

    #[inline]
    pub unsafe fn fields(this: *const Self) -> *const vector_BitField { &raw const (*this).fields_ }

    #[inline]
    pub unsafe fn cpp_scope(this: *const Self) -> *const optional_string { &raw const (*(*this).decl_).cpp_scope }

    #[inline]
    pub unsafe fn GetPosition(this: *const Self) -> SourcePosition { (*((*this).decl_ as *const AstNode)).pos }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        nspace: *mut Namespace,
        parent: *const Type,
        decl: *const BitFieldStructDeclaration,
    ) {
        Type::ctor_Kind(
            this as *mut Type,
            type_base_kind::kBitFieldStructType,
            parent,
            &mut rt::scoped(MaybeSpecializationKey::__Cr_new_nullopt_t_77985(nullopt)).0,
        );

        (*this).base.base.vptr = &raw const BitFieldStructType_VTABLE.0.0.slots as *const rt::Table;
        (*this).namespace_ = nspace;
        (*this).decl_ = decl;
        (*this).fields_ = vector_BitField::new();
    }

    #[inline]
    pub unsafe fn SimpleNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, Self::name(this));
    }
}

pub static AggregateType_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque13AggregateTypeE", Type_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateType {
    pub base: Type,
    pub is_finalized_: bool,
    pub fields_: vector_Field,
    pub namespace_: *mut Namespace,
    pub name_: basic_string<i8>,
    pub methods_: vector_Method_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateType_vtable {
    pub destroy: unsafe fn(*mut AggregateType),
    pub delete: unsafe fn(*mut AggregateType),
    pub IsSubtypeOf: unsafe fn(*const AggregateType, *const Type) -> bool,
    pub SimpleName: unsafe fn(*mut basic_string<i8>, *const AggregateType),
    pub IsConstexpr: unsafe fn(*const AggregateType) -> bool,
    pub IsTransient: unsafe fn(*const AggregateType) -> bool,
    pub NonConstexprVersion: unsafe fn(*const AggregateType) -> *const Type,
    pub GetConstexprGeneratedTypeName: unsafe fn(*mut basic_string<i8>, *const AggregateType),
    pub GetTypeCheckers: unsafe fn(*mut vector_TypeChecker, *const AggregateType),
    pub GetRuntimeType: unsafe fn(*mut basic_string<i8>, *const AggregateType),
    pub GetDebugType: unsafe fn(*mut basic_string<i8>, *const AggregateType),
    pub SetConstexprVersion: unsafe fn(*const AggregateType, *const Type),
    pub ConstexprVersion: unsafe fn(*const AggregateType) -> *const Type,
    pub AlignmentLog2: unsafe fn(*const AggregateType) -> usize,
    pub ToExplicitString: unsafe fn(*mut basic_string<i8>, *const AggregateType),
    pub GetGeneratedTypeNameImpl: unsafe fn(*mut basic_string<i8>, *const AggregateType),
    pub GetGeneratedTNodeTypeNameImpl: unsafe fn(*mut basic_string<i8>, *const AggregateType),
    pub SimpleNameImpl: unsafe fn(*mut basic_string<i8>, *const AggregateType),
    pub Finalize: unsafe fn(*const AggregateType),
    pub RegisterField: unsafe fn(*mut AggregateType, *mut Field) -> *const Field,
}

impl rt::Destroy for AggregateType {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateType) { AggregateType::dtor(this) }
}

pub static AggregateType_VTABLE: rt::Const<(rt::VTable<AggregateType_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: AggregateType_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: AggregateType_vtable {
        destroy: AggregateType::dtor,
        delete: |p0| unsafe {
            AggregateType::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsSubtypeOf: |p0, p1| unsafe { Type::IsSubtypeOf(p0 as *const Type, p1) },
        SimpleName: |p0, p1| unsafe { Type::SimpleName(p0, p1 as *const Type) },
        IsConstexpr: |p0| unsafe { Type::IsConstexpr(p0 as *const Type) },
        IsTransient: |p0| unsafe { Type::IsTransient(p0 as *const Type) },
        NonConstexprVersion: |p0| unsafe { Type::NonConstexprVersion(p0 as *const Type) },
        GetConstexprGeneratedTypeName: |p0, p1| unsafe { Type::GetConstexprGeneratedTypeName(p0, p1 as *const Type) },
        GetTypeCheckers: AggregateType::GetTypeCheckers,
        GetRuntimeType: |p0, p1| unsafe { Type::GetRuntimeType(p0, p1 as *const Type) },
        GetDebugType: |p0, p1| unsafe { Type::GetDebugType(p0, p1 as *const Type) },
        SetConstexprVersion: |p0, p1| unsafe { Type::SetConstexprVersion(p0 as *const Type, p1) },
        ConstexprVersion: |p0| unsafe { Type::ConstexprVersion(p0 as *const Type) },
        AlignmentLog2: |p0| unsafe { Type::AlignmentLog2(p0 as *const Type) },
        ToExplicitString: |p0, p1| rt::pure_virtual(),
        GetGeneratedTypeNameImpl: AggregateType::GetGeneratedTypeNameImpl,
        GetGeneratedTNodeTypeNameImpl: AggregateType::GetGeneratedTNodeTypeNameImpl,
        SimpleNameImpl: AggregateType::SimpleNameImpl,
        Finalize: |p0| rt::pure_virtual(),
        RegisterField: AggregateType::RegisterField,
    },
},));

impl AggregateType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const AggregateType_VTABLE.0.0.slots as *const rt::Table;
        vector_Method_ptr::__Cr_dtor_29b11(&raw mut (*this).methods_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name_);
        vector_Field::__Cr_dtor_b4e73(&raw mut (*this).fields_);
        Type::dtor(this as *mut Type);
    }

    #[inline]
    pub unsafe fn DynamicCast(declarable: *const TypeBase) -> *const Self {
        if declarable.is_null() {
            return std::ptr::null::<Self>();
        }
        if !TypeBase::IsAggregateType(declarable) {
            return std::ptr::null::<Self>();
        }
        declarable as *const Self
    }

    #[inline]
    pub unsafe fn GetGeneratedTypeNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn GetGeneratedTNodeTypeNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn fields(this: *const Self) -> *const vector_Field {
        if !(*(this as *mut Self)).is_finalized_ {
            rt::ok!(((**(this as *const *const AggregateType_vtable)).Finalize)(this));
        }
        &raw const (*this).fields_
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).name_ }

    #[inline]
    pub unsafe fn nspace(this: *const Self) -> *mut Namespace { (*this).namespace_ }

    #[inline]
    pub unsafe fn RegisterField(this: *mut Self, field: *mut Field) -> *const Field {
        vector_Field::__Cr_push_back_Field_ref_3bafa(&raw mut (*this).fields_, field);
        vector_Field::back(&raw mut (*this).fields_)
    }

    #[inline]
    pub unsafe fn RegisterMethod(this: *mut Self, method: *mut Method) {
        vector_Method_ptr::__Cr_push_back_T_dbd19(&raw mut (*this).methods_, method);
    }

    #[inline]
    pub unsafe fn GetTypeCheckers(ret: *mut vector_TypeChecker, this: *const Self) {
        {
            rt::temp!(t_1, [TypeChecker; 1]);
            vector_TypeChecker::ctor_initializer_list_TypeChecker(
                ret,
                initializer_list::<TypeChecker> {
                    __begin_: {
                        let a_2 = t_1.p() as *mut TypeChecker;
                        {
                            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                                &raw mut (*a_2).type_,
                                &raw const (*this).name_,
                            );

                            <basic_string<i8>>::ctor_0(
                                &raw mut (*a_2).weak_ref_to,
                                rt::EMPTY.as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                        }
                        t_1.live()
                    } as *const TypeChecker,
                    __size_: 1,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        kind: TypeBase_Kind,
        parent: *const Type,
        nspace: *mut Namespace,
        name: *const basic_string<i8>,
        specialized_from: *mut MaybeSpecializationKey,
    ) {
        {
            rt::temp!(t_1, MaybeSpecializationKey);
            Type::ctor_Kind(this as *mut Type, kind, parent, {
                MaybeSpecializationKey::ctor_MaybeSpecializationKey_ref(t_1.p(), specialized_from);
                t_1.live()
            });
        }

        (*this).base.base.vptr = &raw const AggregateType_VTABLE.0.0.slots as *const rt::Table;
        (*this).is_finalized_ = false;
        (*this).fields_ = vector_Field::new();

        (*this).namespace_ = nspace;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).name_, name);

        (*this).methods_ = vector_Method_ptr::new();
    }

    #[inline]
    pub unsafe fn SimpleNameImpl(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).name_);
    }
}

pub static StructType_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque10StructTypeE", AggregateType_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructType {
    pub base: AggregateType,
    pub decl_: *const StructDeclaration,
    pub generated_type_name_: basic_string<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructType_vtable {
    pub destroy: unsafe fn(*mut StructType),
    pub delete: unsafe fn(*mut StructType),
    pub IsSubtypeOf: unsafe fn(*const StructType, *const Type) -> bool,
    pub SimpleName: unsafe fn(*mut basic_string<i8>, *const StructType),
    pub IsConstexpr: unsafe fn(*const StructType) -> bool,
    pub IsTransient: unsafe fn(*const StructType) -> bool,
    pub NonConstexprVersion: unsafe fn(*const StructType) -> *const Type,
    pub GetConstexprGeneratedTypeName: unsafe fn(*mut basic_string<i8>, *const StructType),
    pub GetTypeCheckers: unsafe fn(*mut vector_TypeChecker, *const StructType),
    pub GetRuntimeType: unsafe fn(*mut basic_string<i8>, *const StructType),
    pub GetDebugType: unsafe fn(*mut basic_string<i8>, *const StructType),
    pub SetConstexprVersion: unsafe fn(*const StructType, *const Type),
    pub ConstexprVersion: unsafe fn(*const StructType) -> *const Type,
    pub AlignmentLog2: unsafe fn(*const StructType) -> usize,
    pub ToExplicitString: unsafe fn(*mut basic_string<i8>, *const StructType),
    pub GetGeneratedTypeNameImpl: unsafe fn(*mut basic_string<i8>, *const StructType),
    pub GetGeneratedTNodeTypeNameImpl: unsafe fn(*mut basic_string<i8>, *const StructType),
    pub SimpleNameImpl: unsafe fn(*mut basic_string<i8>, *const StructType),
    pub Finalize: unsafe fn(*const StructType),
    pub RegisterField: unsafe fn(*mut StructType, *mut Field) -> *const Field,
}

pub static StructType_VTABLE: rt::Const<(rt::VTable<StructType_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: StructType_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: StructType_vtable {
        destroy: StructType::dtor,
        delete: |p0| unsafe {
            StructType::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsSubtypeOf: |p0, p1| unsafe { Type::IsSubtypeOf(p0 as *const Type, p1) },
        SimpleName: |p0, p1| unsafe { Type::SimpleName(p0, p1 as *const Type) },
        IsConstexpr: |p0| unsafe { Type::IsConstexpr(p0 as *const Type) },
        IsTransient: |p0| unsafe { Type::IsTransient(p0 as *const Type) },
        NonConstexprVersion: |p0| unsafe { Type::NonConstexprVersion(p0 as *const Type) },
        GetConstexprGeneratedTypeName: |p0, p1| unsafe { Type::GetConstexprGeneratedTypeName(p0, p1 as *const Type) },
        GetTypeCheckers: |p0, p1| unsafe { AggregateType::GetTypeCheckers(p0, p1 as *const AggregateType) },
        GetRuntimeType: |p0, p1| unsafe { Type::GetRuntimeType(p0, p1 as *const Type) },
        GetDebugType: |p0, p1| unsafe { Type::GetDebugType(p0, p1 as *const Type) },
        SetConstexprVersion: |p0, p1| unsafe { Type::SetConstexprVersion(p0 as *const Type, p1) },
        ConstexprVersion: |p0| unsafe { Type::ConstexprVersion(p0 as *const Type) },
        AlignmentLog2: StructType::AlignmentLog2,
        ToExplicitString: StructType::ToExplicitString,
        GetGeneratedTypeNameImpl: StructType::GetGeneratedTypeNameImpl,
        GetGeneratedTNodeTypeNameImpl: |p0, p1| unsafe {
            AggregateType::GetGeneratedTNodeTypeNameImpl(p0, p1 as *const AggregateType)
        },
        SimpleNameImpl: StructType::SimpleNameImpl,
        Finalize: StructType::Finalize,
        RegisterField: |p0, p1| unsafe { AggregateType::RegisterField(p0 as *mut AggregateType, p1) },
    },
},));

impl StructType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).generated_type_name_);
        AggregateType::dtor(this as *mut AggregateType);
    }

    #[inline]
    pub unsafe fn torque_DynamicCast_TypeBase_ptr_9dac5(declarable: *const TypeBase) -> *const Self {
        if declarable.is_null() {
            return std::ptr::null::<Self>();
        }
        if !TypeBase::IsStructType(declarable) {
            return std::ptr::null::<Self>();
        }
        declarable as *const Self
    }

    #[inline]
    pub unsafe fn torque_DynamicCast_TypeBase_ptr_65c3d(declarable: *mut TypeBase) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !TypeBase::IsStructType(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *const TypeBase) -> *const Self { declarable as *const Self }
}

pub type StructType_ClassificationFlag = i32;
pub mod struct_type_classification_flag {
    pub const kEmpty: i32 = 0;
    pub const kStrongTagged: i32 = 1 << 0;
    pub const kWeakTagged: i32 = 1 << 1;
    pub const kUntagged: i32 = 1 << 2;
}

pub type ObjectSlotKind = u8;
pub mod object_slot_kind {
    pub const kNoPointer: u8 = 0;
    pub const kStrongPointer: u8 = 1;
    pub const kMaybeObjectPointer: u8 = 2;
    pub const kCustomWeakPointer: u8 = 3;
}

pub static ClassType_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque9ClassTypeE",
    AggregateType_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassType {
    pub base: AggregateType,
    pub header_size_: usize,
    pub size_: ResidueClass,
    pub flags_: Flags<i32>,
    pub generates_: basic_string<i8>,
    pub decl_: *const ClassDeclaration,
    pub alias_: *const TypeAlias,
    pub own_instance_type_: __Cr_optional_15d95<i32>,
    pub instance_type_range_: optional_pair_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassType_vtable {
    pub destroy: unsafe fn(*mut ClassType),
    pub delete: unsafe fn(*mut ClassType),
    pub IsSubtypeOf: unsafe fn(*const ClassType, *const Type) -> bool,
    pub SimpleName: unsafe fn(*mut basic_string<i8>, *const ClassType),
    pub IsConstexpr: unsafe fn(*const ClassType) -> bool,
    pub IsTransient: unsafe fn(*const ClassType) -> bool,
    pub NonConstexprVersion: unsafe fn(*const ClassType) -> *const Type,
    pub GetConstexprGeneratedTypeName: unsafe fn(*mut basic_string<i8>, *const ClassType),
    pub GetTypeCheckers: unsafe fn(*mut vector_TypeChecker, *const ClassType),
    pub GetRuntimeType: unsafe fn(*mut basic_string<i8>, *const ClassType),
    pub GetDebugType: unsafe fn(*mut basic_string<i8>, *const ClassType),
    pub SetConstexprVersion: unsafe fn(*const ClassType, *const Type),
    pub ConstexprVersion: unsafe fn(*const ClassType) -> *const Type,
    pub AlignmentLog2: unsafe fn(*const ClassType) -> usize,
    pub ToExplicitString: unsafe fn(*mut basic_string<i8>, *const ClassType),
    pub GetGeneratedTypeNameImpl: unsafe fn(*mut basic_string<i8>, *const ClassType),
    pub GetGeneratedTNodeTypeNameImpl: unsafe fn(*mut basic_string<i8>, *const ClassType),
    pub SimpleNameImpl: unsafe fn(*mut basic_string<i8>, *const ClassType),
    pub Finalize: unsafe fn(*const ClassType),
    pub RegisterField: unsafe fn(*mut ClassType, *mut Field) -> *const Field,
}

pub static ClassType_VTABLE: rt::Const<(rt::VTable<ClassType_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ClassType_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ClassType_vtable {
        destroy: ClassType::dtor,
        delete: |p0| unsafe {
            ClassType::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsSubtypeOf: |p0, p1| unsafe { Type::IsSubtypeOf(p0 as *const Type, p1) },
        SimpleName: |p0, p1| unsafe { Type::SimpleName(p0, p1 as *const Type) },
        IsConstexpr: |p0| unsafe { Type::IsConstexpr(p0 as *const Type) },
        IsTransient: ClassType::IsTransient,
        NonConstexprVersion: |p0| unsafe { Type::NonConstexprVersion(p0 as *const Type) },
        GetConstexprGeneratedTypeName: |p0, p1| unsafe { Type::GetConstexprGeneratedTypeName(p0, p1 as *const Type) },
        GetTypeCheckers: |p0, p1| unsafe { AggregateType::GetTypeCheckers(p0, p1 as *const AggregateType) },
        GetRuntimeType: |p0, p1| unsafe { Type::GetRuntimeType(p0, p1 as *const Type) },
        GetDebugType: |p0, p1| unsafe { Type::GetDebugType(p0, p1 as *const Type) },
        SetConstexprVersion: |p0, p1| unsafe { Type::SetConstexprVersion(p0 as *const Type, p1) },
        ConstexprVersion: |p0| unsafe { Type::ConstexprVersion(p0 as *const Type) },
        AlignmentLog2: |p0| unsafe { Type::AlignmentLog2(p0 as *const Type) },
        ToExplicitString: ClassType::ToExplicitString,
        GetGeneratedTypeNameImpl: ClassType::GetGeneratedTypeNameImpl,
        GetGeneratedTNodeTypeNameImpl: ClassType::GetGeneratedTNodeTypeNameImpl,
        SimpleNameImpl: |p0, p1| unsafe { AggregateType::SimpleNameImpl(p0, p1 as *const AggregateType) },
        Finalize: ClassType::Finalize,
        RegisterField: ClassType::RegisterField,
    },
},));

impl ClassType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).generates_);
        AggregateType::dtor(this as *mut AggregateType);
    }

    #[inline]
    pub unsafe fn torque_DynamicCast_TypeBase_ptr_1698a(declarable: *const TypeBase) -> *const Self {
        if declarable.is_null() {
            return std::ptr::null::<Self>();
        }
        if !TypeBase::IsClassType(declarable) {
            return std::ptr::null::<Self>();
        }
        declarable as *const Self
    }

    #[inline]
    pub unsafe fn torque_DynamicCast_TypeBase_ptr_7b8b7(declarable: *mut TypeBase) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !TypeBase::IsClassType(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *const TypeBase) -> *const Self { declarable as *const Self }

    #[inline]
    pub unsafe fn IsExtern(this: *const Self) -> bool {
        base_op_and_T_T_10d27((*(this as *mut Self)).flags_, class_flag::kExtern).to_i32() != 0
    }

    #[inline]
    pub unsafe fn DoNotGenerateInstanceTypeCheck(this: *const Self) -> bool {
        base_op_and_T_T_10d27((*(this as *mut Self)).flags_, class_flag::kDoNotGenerateInstanceTypeCheck).to_i32() != 0
    }

    #[inline]
    pub unsafe fn IsTransient(this: *const Self) -> bool {
        base_op_and_T_T_10d27((*(this as *mut Self)).flags_, class_flag::kTransient).to_i32() != 0
    }

    #[inline]
    pub unsafe fn IsAbstract(this: *const Self) -> bool {
        base_op_and_T_T_10d27((*(this as *mut Self)).flags_, class_flag::kAbstract).to_i32() != 0
    }

    #[inline]
    pub unsafe fn IsLayoutDefinedInCpp(this: *const Self) -> bool {
        base_op_and_T_T_10d27((*(this as *mut Self)).flags_, class_flag::kCppObjectLayoutDefinition).to_i32() != 0
    }

    #[inline]
    pub unsafe fn HasSameInstanceTypeAsParent(this: *const Self) -> bool {
        base_op_and_T_T_10d27((*(this as *mut Self)).flags_, class_flag::kHasSameInstanceTypeAsParent).to_i32() != 0
    }

    #[inline]
    pub unsafe fn ShouldGenerateCppObjectLayoutDefinitionAsserts(this: *const Self) -> bool {
        base_op_and_T_T_10d27((*(this as *mut Self)).flags_, class_flag::kCppObjectLayoutDefinition).to_i32() != 0
            && base_op_and_T_T_10d27((*(this as *mut Self)).flags_, class_flag::kGenerateCppClassDefinitions).to_i32()
                != 0
    }

    #[inline]
    pub unsafe fn ShouldExport(this: *const Self) -> bool {
        base_op_and_T_T_10d27((*(this as *mut Self)).flags_, class_flag::kExport).to_i32() != 0
    }

    #[inline]
    pub unsafe fn IsShape(this: *const Self) -> bool {
        base_op_and_T_T_10d27((*(this as *mut Self)).flags_, class_flag::kIsShape).to_i32() != 0
    }

    #[inline]
    pub unsafe fn header_size(this: *const Self) -> usize {
        if !(*(&raw const (*this).base as *mut AggregateType)).is_finalized_ {
            rt::ok!(Self::Finalize(this));
        }
        (*this).header_size_
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> ResidueClass {
        if !(*(&raw const (*this).base as *mut AggregateType)).is_finalized_ {
            rt::ok!(Self::Finalize(this));
        }
        (*this).size_
    }

    #[inline]
    pub unsafe fn GetSuperClass(this: *const Self) -> *const Self {
        if Type::parent(this as *const Type).is_null() {
            return std::ptr::null::<Self>();
        }
        if TypeBase::IsClassType(Type::parent(this as *const Type) as *const TypeBase) {
            Self::torque_DynamicCast_TypeBase_ptr_1698a(Type::parent(this as *const Type) as *const TypeBase)
        } else {
            std::ptr::null::<Self>()
        }
    }

    #[inline]
    pub unsafe fn RegisterField(this: *mut Self, field: *mut Field) -> *const Field {
        rt::temp!(t_1, Field);
        AggregateType::RegisterField(this as *mut AggregateType, {
            Field::torque_ctor_Field_ref_d44ae(t_1.p(), field);
            t_1.live()
        })
    }

    #[inline]
    pub unsafe fn GetInstanceTypeConstraints(this: *const Self) -> *const InstanceTypeConstraints {
        &raw const (*(*this).decl_).instance_type_constraints
    }

    #[inline]
    pub unsafe fn IsHighestInstanceTypeWithinParent(this: *const Self) -> bool {
        base_op_and_T_T_10d27((*(this as *mut Self)).flags_, class_flag::kHighestInstanceTypeWithinParent).to_i32() != 0
    }

    #[inline]
    pub unsafe fn IsLowestInstanceTypeWithinParent(this: *const Self) -> bool {
        base_op_and_T_T_10d27((*(this as *mut Self)).flags_, class_flag::kLowestInstanceTypeWithinParent).to_i32() != 0
    }

    #[inline]
    pub unsafe fn HasUndefinedLayout(this: *const Self) -> bool {
        base_op_and_T_T_10d27((*(this as *mut Self)).flags_, class_flag::kUndefinedLayout).to_i32() != 0
    }

    #[inline]
    pub unsafe fn GetPosition(this: *const Self) -> SourcePosition { (*((*this).decl_ as *const AstNode)).pos }
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, t: *const Type) -> *mut ostream {
    {
        rt::temp!(t_1, basic_string<i8>);
        op_shl_i8_char_traits_i8_allocator_i8(os, {
            rt::ok!(Type::ToString(t_1.p(), t));
            t_1.live()
        });
    }
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitResult {
    pub type_: *const Type,
    pub constexpr_value_: optional_string,
    pub stack_range_: __Cr_optional_15d95<StackRange>,
}

impl rt::Destroy for VisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut VisitResult) { VisitResult::dtor(this) }
}

impl VisitResult {
    #[inline]
    pub unsafe fn torque_ctor_VisitResult_ref_dcf38(this: *mut Self, p1: *const Self) {
        (*this).type_ = (*p1).type_;
        optional_string::__Cr_ctor_optional_string_ref_c1eb7(
            &raw mut (*this).constexpr_value_,
            &raw const (*p1).constexpr_value_,
        );
        (*this).stack_range_ = (*p1).stack_range_;
    }

    #[inline]
    pub unsafe fn torque_ctor_VisitResult_ref_8bba7(this: *mut Self, p1: *mut Self) {
        (*this).type_ = (*p1).type_;
        optional_string::__Cr_ctor_optional_string_ref_aba3b(
            &raw mut (*this).constexpr_value_,
            &raw mut (*p1).constexpr_value_,
        );
        (*this).stack_range_ = (*p1).stack_range_;
    }

    #[inline]
    pub unsafe fn torque_op_assign_VisitResult_ref_f17c7(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).type_ = (*p1).type_;
        optional_string::__Cr_op_assign_optional_string_ref_956fb(
            &raw mut (*this).constexpr_value_,
            &raw const (*p1).constexpr_value_,
        );
        (*this).stack_range_ = (*p1).stack_range_;
        this
    }

    #[inline]
    pub unsafe fn torque_op_assign_VisitResult_ref_6850e(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).type_ = (*p1).type_;
        optional_string::__Cr_op_assign_optional_string_ref_dc68f(
            &raw mut (*this).constexpr_value_,
            &raw mut (*p1).constexpr_value_,
        );
        (*this).stack_range_ = (*p1).stack_range_;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { optional_string::__Cr_dtor_32709(&raw mut (*this).constexpr_value_); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: std::ptr::null::<Type>(),
            constexpr_value_: optional_string::__Cr_new_5e35f(),
            stack_range_: __Cr_optional_15d95::<StackRange>::__Cr_new_0c043(),
        }
    }

    #[inline]
    pub unsafe fn ctor_Type_ptr_string_ref(
        this: *mut Self,
        type_: *const Type,
        constexpr_value: *const basic_string<i8>,
    ) {
        (*this).type_ = type_;
        optional_string::__Cr_ctor_string_ref_389_bcf1b(&raw mut (*this).constexpr_value_, constexpr_value);

        (*this).stack_range_ = __Cr_optional_15d95::<StackRange>::__Cr_new_0c043();
    }

    #[inline]
    pub unsafe fn ctor_Type_ptr_StackRange(this: *mut Self, type_: *const Type, stack_range: StackRange) {
        (*this).type_ = type_;
        (*this).constexpr_value_ = optional_string::__Cr_new_5e35f();

        (*this).stack_range_ = __Cr_optional_15d95::<StackRange>::__Cr_new_T_389_124fd(stack_range);
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> *const Type { (*this).type_ }

    #[inline]
    pub unsafe fn constexpr_value(this: *const Self) -> *const basic_string<i8> {
        optional_string::__Cr_op_deref_const_09ebd(&raw const (*this).constexpr_value_)
    }

    #[inline]
    pub unsafe fn stack_range(this: *const Self) -> *const StackRange {
        __Cr_optional_15d95::<StackRange>::__Cr_op_deref_const_b74bd(&raw const (*this).stack_range_)
    }

    #[inline]
    pub unsafe fn SetType(this: *mut Self, new_type: *const Type) { (*this).type_ = new_type; }

    #[inline]
    pub unsafe fn IsOnStack(this: *const Self) -> bool {
        !__Cr_op_eq_T_nullopt_t_129_142c9::<StackRange>(&raw const (*this).stack_range_, nullopt)
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).type_ == (*other).type_
            && op_eq_string_string_0(&raw const (*this).constexpr_value_, &raw const (*other).constexpr_value_)
            && op_eq_StackRange_StackRange_0(&raw const (*this).stack_range_, &raw const (*other).stack_range_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitResultVector {
    pub base: vector_VisitResult,
}

impl rt::Destroy for VisitResultVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VisitResultVector) { VisitResultVector::dtor(this) }
}

impl VisitResultVector {
    #[inline]
    pub unsafe fn new_VisitResultVector_ref(p1: *mut Self) -> Self {
        Self { base: vector_VisitResult::__Cr_new_T_8c437(p1 as *mut vector_VisitResult) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_VisitResult::ctor_vector_VisitResult_ref(
            this as *mut vector_VisitResult,
            p1 as *const vector_VisitResult,
        );
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_VisitResult::op_assign_vector_VisitResult_ref(
            this as *mut vector_VisitResult,
            p1 as *mut vector_VisitResult,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_VisitResult::__Cr_dtor_83cb9(this as *mut vector_VisitResult); }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: vector_VisitResult::new() } }

    #[inline]
    pub unsafe fn ctor_initializer_list_VisitResult(this: *mut Self, init: initializer_list<VisitResult>) {
        vector_VisitResult::ctor_initializer_list_VisitResult(this as *mut vector_VisitResult, init);
    }

    #[inline]
    pub unsafe fn ComputeTypeVector(ret: *mut vector_const_Type_ptr, this: *const Self) {
        *ret = vector_const_Type_ptr::new();
        let _result = rt::guard(ret);
        for visit_result in rt::each(
            vector_VisitResult::begin_const(this as *const vector_VisitResult).__i_,
            vector_VisitResult::end_const(this as *const vector_VisitResult).__i_,
        ) {
            vector_const_Type_ptr::__Cr_push_back_T_208ff(ret, VisitResult::type_(visit_result));
        }
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LabelDeclaration {
    pub name: *mut Identifier,
    pub types: vector_const_Type_ptr,
}

impl rt::Destroy for LabelDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut LabelDeclaration) { LabelDeclaration::dtor(this) }
}

impl LabelDeclaration {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { name: (*p1).name, types: vector_const_Type_ptr::__Cr_new_T_8c437(&raw mut (*p1).types) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).name = (*p1).name;
        vector_const_Type_ptr::__Cr_ctor_T_7b1d7(&raw mut (*this).types, &raw const (*p1).types);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_const_Type_ptr::__Cr_dtor_29b11(&raw mut (*this).types); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterTypes {
    pub types: vector_const_Type_ptr,
    pub var_args: bool,
}

impl rt::Destroy for ParameterTypes {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterTypes) { ParameterTypes::dtor(this) }
}

impl ParameterTypes {
    #[inline]
    pub unsafe fn new() -> Self { Self { types: vector_const_Type_ptr::new(), var_args: false } }

    #[inline]
    pub unsafe fn new_ParameterTypes_ref(p1: *mut Self) -> Self {
        Self { types: vector_const_Type_ptr::__Cr_new_T_8c437(&raw mut (*p1).types), var_args: (*p1).var_args }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_const_Type_ptr::__Cr_ctor_T_7b1d7(&raw mut (*this).types, &raw const (*p1).types);
        (*this).var_args = (*p1).var_args;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        vector_const_Type_ptr::__Cr_op_assign_T_9e5ab(&raw mut (*this).types, &raw const (*p1).types);
        (*this).var_args = (*p1).var_args;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_const_Type_ptr::__Cr_dtor_29b11(&raw mut (*this).types); }
}

pub type ParameterMode = i32;
pub mod parameter_mode {
    pub const kProcessImplicit: i32 = 0;
    pub const kIgnoreImplicit: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Signature {
    pub parameter_names: __Cr_vector_Identifier_ptr_91199,
    pub arguments_variable: optional_string,
    pub parameter_types: ParameterTypes,
    pub implicit_count: usize,
    pub return_type: *const Type,
    pub labels: LabelDeclarationVector,
    pub transitioning: bool,
}

impl rt::Destroy for Signature {
    #[inline(always)]
    unsafe fn destroy(this: *mut Signature) { Signature::dtor(this) }
}

impl Signature {
    #[inline]
    pub unsafe fn torque_ctor_Signature_ref_a3ed6(this: *mut Self, p1: *const Self) {
        __Cr_vector_Identifier_ptr_91199::__Cr_ctor_T_7b1d7(
            &raw mut (*this).parameter_names,
            &raw const (*p1).parameter_names,
        );

        optional_string::__Cr_ctor_optional_string_ref_c1eb7(
            &raw mut (*this).arguments_variable,
            &raw const (*p1).arguments_variable,
        );

        ParameterTypes::ctor(&raw mut (*this).parameter_types, &raw const (*p1).parameter_types);

        (*this).implicit_count = (*p1).implicit_count;
        (*this).return_type = (*p1).return_type;
        LabelDeclarationVector::ctor_LabelDeclarationVector_ref(&raw mut (*this).labels, &raw const (*p1).labels);
        (*this).transitioning = (*p1).transitioning;
    }

    #[inline]
    pub unsafe fn torque_ctor_Signature_ref_a6f5d(this: *mut Self, p1: *mut Self) {
        (*this).parameter_names = __Cr_vector_Identifier_ptr_91199::__Cr_new_T_8c437(&raw mut (*p1).parameter_names);
        optional_string::__Cr_ctor_optional_string_ref_aba3b(
            &raw mut (*this).arguments_variable,
            &raw mut (*p1).arguments_variable,
        );
        (*this).parameter_types = ParameterTypes::new_ParameterTypes_ref(&raw mut (*p1).parameter_types);
        (*this).implicit_count = (*p1).implicit_count;
        (*this).return_type = (*p1).return_type;
        (*this).labels = LabelDeclarationVector::__Cr_new_T_8c437(&raw mut (*p1).labels);
        (*this).transitioning = (*p1).transitioning;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LabelDeclarationVector::__Cr_dtor_50f09(&raw mut (*this).labels);
        ParameterTypes::dtor(&raw mut (*this).parameter_types);
        optional_string::__Cr_dtor_32709(&raw mut (*this).arguments_variable);
        __Cr_vector_Identifier_ptr_91199::__Cr_dtor_29b11(&raw mut (*this).parameter_names);
    }

    #[inline]
    pub unsafe fn ctor_vector_Identifier_ptr(
        this: *mut Self,
        n: *mut __Cr_vector_Identifier_ptr_91199,
        arguments_variable: *mut optional_string,
        p: *mut ParameterTypes,
        i: usize,
        r: *const Type,
        l: *mut LabelDeclarationVector,
        transitioning: bool,
    ) {
        (*this).parameter_names = __Cr_vector_Identifier_ptr_91199::__Cr_new_T_8c437(n);

        optional_string::__Cr_ctor_optional_string_ref_c1eb7(&raw mut (*this).arguments_variable, arguments_variable);

        (*this).parameter_types = ParameterTypes::new_ParameterTypes_ref(p);

        (*this).implicit_count = i;
        (*this).return_type = r;
        (*this).labels = LabelDeclarationVector::__Cr_new_T_8c437(l);
        (*this).transitioning = transitioning;
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).parameter_names = __Cr_vector_Identifier_ptr_91199::new();
        (*this).arguments_variable = optional_string::__Cr_new_5e35f();
        (*this).parameter_types = ParameterTypes::new();
        (*this).implicit_count = 0;
        (*this).labels = LabelDeclarationVector::new();
        (*this).transitioning = false;
    }

    #[inline]
    pub unsafe fn types(this: *const Self) -> *const vector_const_Type_ptr { &raw const (*this).parameter_types.types }

    #[inline]
    pub unsafe fn ExplicitCount(this: *const Self) -> usize {
        vector_const_Type_ptr::size(Self::types(this)).wrapping_sub((*this).implicit_count)
    }

    #[inline]
    pub unsafe fn GetExplicitTypes(ret: *mut vector_const_Type_ptr, this: *const Self) {
        vector_const_Type_ptr::ctor___wrap_iter_const_Type_ptr_ptr_0(
            ret,
            vector_const_Type_ptr::begin_const(&raw const (*this).parameter_types.types)
                .__Cr_op_add_isize_const_3e81d((*this).implicit_count as isize),
            vector_const_Type_ptr::end_const(&raw const (*this).parameter_types.types),
        );
    }
}
