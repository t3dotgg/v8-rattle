// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/ast.cc, src/ast/ast.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_extension::Extension;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::forward_list::{
    __forward_list_iterator_c8a0, forward_list_const_AstRawString_ptr, op_ne___forward_list_iterator_c8a0_ref,
};
use crate::src::ast::ast_function_literal_id_reindexer::AstFunctionLiteralIdReindexer;
use crate::src::ast::ast_value_factory::{AstBigInt, AstConsString, AstRawString, AstValueFactory};
use crate::src::ast::prettyprinter::CallPrinter;
use crate::src::ast::scopes::{ClassScope, DeclarationScope, Scope};
use crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor;
use crate::src::ast::variables::Variable;
use crate::src::base::bit_field::{
    BitField_DepthKind_0_2, BitField_ElementsKind_4_3, BitField_FunctionSyntaxKind_7_3, BitField_HoleCheckMode_12_1,
    BitField_NodeType_0_6, BitField_OnAbruptResume_7_1, BitField_SpreadPosition_7_2, BitField_Type_6_2,
    BitField_Type_7_4, BitField_Value_6_8, BitField_Value_7_7, BitField_Value_8_7, BitField_bool_10_1,
    BitField_bool_11_1, BitField_bool_12_1, BitField_bool_13_1, BitField_bool_14_1, BitField_bool_2_1,
    BitField_bool_3_1, BitField_bool_6_1, BitField_bool_7_1, BitField_bool_8_1, BitField_bool_9_1, BitField_u32_11_20,
};
use crate::src::base::bounds::IsInRange_NodeType_NodeType;
use crate::src::base::hashing::hash64;
use crate::src::base::hashmap::{
    HashEqualityThenKeyMatcher_Literal_ptr_fn, TemplateHashMapImpl_Literal_ptr_i32_fa46,
    TemplateHashMapImpl_void_ptr_3292,
};
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::numbers::double::double_to_uint64;
use crate::src::base::pointer_with_payload::PointerWithPayload_Expression_bool_1;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::builtins::builtins_constructor::ConstructorBuiltins;
use crate::src::codegen::handler_table::{HandlerTable, HandlerTable_CatchPrediction};
use crate::src::common::globals::{
    AllocationHint, LanguageMode, LookupHoistingMode, VariableKind, allocation_type, kFunctionLiteralIdTopLevel,
    kFunctionLiteralIdTopLevel_, kMaxUInt32, kNoSourcePosition, kNoSourcePosition_, kRelaxedLoad, kReleaseStore,
    variable_mode,
};
use crate::src::copies::lib::__vector::vector::vector_i8;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle_30d8, DirectHandle_ArrayBoilerplateDescription, DirectHandle_FixedArray, DirectHandle_FixedArrayBase,
    DirectHandle_InternalizedString, DirectHandle_Object, DirectHandle_ObjectBoilerplateDescription, HandleScope,
    Handle_ArrayBoilerplateDescription, Handle_ObjectBoilerplateDescription, Handle_SharedFunctionInfo, Handle_String_,
    Handle_TemplateObjectDescription, direct_handle_Smi, direct_handle_Smi_LocalIsolate_ptr, handle_String_,
};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::MaybeHandle_String_;
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::interpreter::bytecode_generator::BytecodeGenerator;
use crate::src::numbers::conversions::{
    BigIntLiteral_Isolate, BigIntLiteral_LocalIsolate, DoubleToSmiInteger, DoubleToUint32IfEqualToSelf,
};
use crate::src::objects::casting::{Cast_FixedArray_FixedArrayBase_Tagged, Cast_FixedDoubleArray_e8c4};
use crate::src::objects::elements_kind::{
    ElementsKind, FIRST_FAST_ELEMENTS_KIND, GetHoleyElementsKind, IsDoubleElementsKind, IsSmiOrObjectElementsKind,
    PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS, PACKED_SMI_ELEMENTS,
};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::function_kind::{FunctionKind, IsAccessorFunction, IsConciseMethod};
use crate::src::objects::function_syntax_kind::{FunctionSyntaxKind, function_syntax_kind};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::objects::SKIP_WRITE_BARRIER;
use crate::src::objects::oddball_predicates::{IsTheHole, IsUninitializedHole};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_FixedArray, Tagged_Map, Tagged_Object, Tagged_Smi};
use crate::src::parsing::preparse_data::ProducedPreparseData;
use crate::src::parsing::rewriter::Processor;
use crate::src::parsing::scanner::Scanner_Location;
use crate::src::parsing::token::{Token, Token_Value};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::{Runtime, Runtime_Function, Runtime_FunctionId};
use crate::src::utils::scoped_list::{
    ScopedList_6af2, ScopedList_Expression_ptr_void_ptr, ScopedList_Statement_ptr_void_ptr,
};
use crate::src::utils::utils::DoubleToBoolean;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_containers::{ZoneVector_ConditionalChainEntry, ZoneVector_NaryOperationEntry};
use crate::src::zone::zone_list::{
    ZoneList_CaseClause_ptr, ZoneList_ClassLiteralProperty_ptr, ZoneList_ClassLiteralStaticElement_ptr,
    ZoneList_Expression_ptr, ZoneList_ObjectLiteralProperty_ptr, ZoneList_Statement_ptr,
    ZoneList_const_AstRawString_ptr,
};

impl AstNode {
    pub unsafe fn AsIterationStatement(this: *mut Self) -> *mut IterationStatement {
        match (*this).node_type() {
            Self::kDoWhileStatement => this as *mut IterationStatement,
            Self::kWhileStatement => this as *mut IterationStatement,
            Self::kForStatement => this as *mut IterationStatement,
            Self::kForInStatement => &raw mut (*(this as *mut ForInStatement)).base.base,
            Self::kForOfStatement => &raw mut (*(this as *mut ForOfStatement)).base.base,
            _ => std::ptr::null_mut::<IterationStatement>(),
        }
    }

    pub unsafe fn AsMaterializedLiteral(this: *mut Self) -> *mut MaterializedLiteral {
        match (*this).node_type() {
            Self::kRegExpLiteral => this as *mut MaterializedLiteral,
            Self::kObjectLiteral => &raw mut (*(this as *mut ObjectLiteral)).base.base,
            Self::kArrayLiteral => &raw mut (*(this as *mut ArrayLiteral)).base.base,
            _ => std::ptr::null_mut::<MaterializedLiteral>(),
        }
    }
}

impl Expression {
    pub unsafe fn IsSmiLiteral(this: *const Self) -> bool {
        (*this).base.IsLiteral()
            && (*AstNode::AsLiteral_const(this as *const AstNode)).type_() as i32 == Literal::kSmi as i32
    }

    pub unsafe fn IsNumberLiteral(this: *const Self) -> bool {
        (*this).base.IsLiteral() && (*AstNode::AsLiteral_const(this as *const AstNode)).IsNumber()
    }

    pub unsafe fn IsStringLiteral(this: *const Self) -> bool {
        (*this).base.IsLiteral()
            && (*AstNode::AsLiteral_const(this as *const AstNode)).type_() as i32 == Literal::kString as i32
    }

    pub unsafe fn IsConsStringLiteral(this: *const Self) -> bool {
        (*this).base.IsLiteral()
            && (*AstNode::AsLiteral_const(this as *const AstNode)).type_() as i32 == Literal::kConsString as i32
    }

    pub unsafe fn IsPropertyName(this: *const Self) -> bool {
        (*this).base.IsLiteral() && Literal::IsPropertyName(AstNode::AsLiteral_const(this as *const AstNode))
    }

    pub unsafe fn IsNullLiteral(this: *const Self) -> bool {
        (*this).base.IsLiteral()
            && (*AstNode::AsLiteral_const(this as *const AstNode)).type_() as i32 == Literal::kNull as i32
    }

    pub unsafe fn IsBooleanLiteral(this: *const Self) -> bool {
        (*this).base.IsLiteral()
            && (*AstNode::AsLiteral_const(this as *const AstNode)).type_() as i32 == Literal::kBoolean as i32
    }

    pub unsafe fn IsTheHoleLiteral(this: *const Self) -> bool {
        (*this).base.IsLiteral()
            && (*AstNode::AsLiteral_const(this as *const AstNode)).type_() as i32 == Literal::kTheHole as i32
    }

    pub unsafe fn IsCompileTimeValue(this: *mut Self) -> bool {
        if (*this).base.IsLiteral() {
            return true;
        }
        let literal = AstNode::AsMaterializedLiteral(this as *mut AstNode);
        if literal.is_null() {
            return false;
        }
        MaterializedLiteral::IsSimple(literal)
    }

    pub unsafe fn IsUndefinedLiteral(this: *const Self) -> bool {
        if (*this).base.IsLiteral()
            && (*AstNode::AsLiteral_const(this as *const AstNode)).type_() as i32 == Literal::kUndefined as i32
        {
            return true;
        }
        let var_proxy = AstNode::AsVariableProxy_const(this as *const AstNode);
        if var_proxy.is_null() {
            return false;
        }
        let var = VariableProxy::var(var_proxy);
        // The global identifier "undefined" is immutable. Everything
        // else could be reassigned.
        !var.is_null()
            && Variable::IsUnallocated(var)
            && AstRawString::IsOneByteEqualTo(VariableProxy::raw_name(var_proxy), c"undefined".as_ptr())
    }

    pub unsafe fn IsLiteralButNotNullOrUndefined(this: *const Self) -> bool {
        (*this).base.IsLiteral() && !Self::IsNullOrUndefinedLiteral(this)
    }

    pub unsafe fn ToBooleanIsTrue(this: *const Self) -> bool {
        (*this).base.IsLiteral() && Literal::ToBooleanIsTrue(AstNode::AsLiteral_const(this as *const AstNode))
    }

    pub unsafe fn ToBooleanIsFalse(this: *const Self) -> bool {
        (*this).base.IsLiteral() && Literal::ToBooleanIsFalse(AstNode::AsLiteral_const(this as *const AstNode))
    }

    pub unsafe fn IsPrivateName(this: *const Self) -> bool {
        (*this).base.IsVariableProxy()
            && VariableProxy::IsPrivateName(AstNode::AsVariableProxy_const(this as *const AstNode))
    }

    pub unsafe fn IsValidReferenceExpression(this: *const Self) -> bool {
        (*this).base.IsProperty()
            || ((*this).base.IsVariableProxy()
                && VariableProxy::IsValidReferenceExpression(AstNode::AsVariableProxy_const(this as *const AstNode)))
    }

    pub unsafe fn IsAnonymousFunctionDefinition(this: *const Self) -> bool {
        ((*this).base.IsFunctionLiteral()
            && FunctionLiteral::IsAnonymousFunctionDefinition(AstNode::AsFunctionLiteral_const(this as *const AstNode)))
            || ((*this).base.IsClassLiteral()
                && ClassLiteral::IsAnonymousFunctionDefinition(AstNode::AsClassLiteral_const(this as *const AstNode)))
    }

    pub unsafe fn IsConciseMethodDefinition(this: *const Self) -> bool {
        (*this).base.IsFunctionLiteral()
            && IsConciseMethod(FunctionLiteral::kind(AstNode::AsFunctionLiteral_const(this as *const AstNode)))
    }

    pub unsafe fn IsAccessorFunctionDefinition(this: *const Self) -> bool {
        (*this).base.IsFunctionLiteral()
            && IsAccessorFunction(FunctionLiteral::kind(AstNode::AsFunctionLiteral_const(this as *const AstNode)))
    }
}

impl VariableProxy {
    pub unsafe fn ctor_Variable_ptr(this: *mut Self, var: *mut Variable, start_position: i32) {
        *(this as *mut Expression) = Expression::new(start_position, AstNode::kVariableProxy);
        (*this).raw_name_ = Variable::raw_name(var);
        (*this).next_unresolved_ = std::ptr::null_mut::<Self>();
        (*this).base.base.bit_field_ |= BitField_bool_7_1::encode(false)
            | BitField_bool_8_1::encode(false)
            | BitField_HoleCheckMode_12_1::encode(hole_check_mode::kElided);
        Self::BindTo(this, var, variable_proxy_binding_mode::kMarkUse);
    }

    pub unsafe fn ctor(this: *mut Self, copy_from: *const Self) {
        *(this as *mut Expression) = Expression::new((*copy_from).base.base.position(), AstNode::kVariableProxy);
        (*this).next_unresolved_ = std::ptr::null_mut::<Self>();
        (*this).base.base.bit_field_ = (*copy_from).base.base.bit_field_;
        (*this).raw_name_ = (*copy_from).raw_name_;
    }

    pub unsafe fn BindTo(this: *mut Self, var: *mut Variable, mode: VariableProxy_BindingMode) {
        Self::set_var(this, var);
        Self::set_is_resolved(this);
        if mode == variable_proxy_binding_mode::kMarkUse {
            Variable::set_is_used(var);
        }
        if Self::is_assigned(this) {
            Variable::SetMaybeAssigned(var);
        }
    }
}

impl Assignment {
    pub unsafe fn ctor(
        this: *mut Self,
        node_type: AstNode_NodeType,
        op: Token_Value,
        target: *mut Expression,
        value: *mut Expression,
        pos: i32,
    ) {
        *(this as *mut Expression) = Expression::new(pos, node_type);
        (*this).target_ = target;
        (*this).value_ = value;
        (*this).base.base.bit_field_ |= BitField_Value_7_7::encode(op);
    }
}

impl FunctionLiteral {
    pub unsafe fn set_raw_inferred_name(this: *mut Self, raw_inferred_name: *mut AstConsString) {
        (*this).raw_inferred_name_ = raw_inferred_name;
        DeclarationScope::set_has_inferred_function_name(Self::scope(this), true);
    }

    pub unsafe fn GetInferredName(this: *mut Self, isolate: *mut Isolate) -> Handle_String_ {
        if !(*this).raw_inferred_name_.is_null() {
            return AstConsString::GetString_Isolate((*this).raw_inferred_name_, isolate);
        }
        handle_String_(SharedFunctionInfo::inferred_name((*this).shared_function_info_.op_arrow().op_arrow()), isolate)
    }

    pub unsafe fn set_shared_function_info(this: *mut Self, shared_function_info: Handle_SharedFunctionInfo) {
        let _cmp = CmpEQImpl_i32_i32(
            SharedFunctionInfo::function_literal_id(shared_function_info.op_arrow().op_arrow(), kRelaxedLoad),
            (*this).function_literal_id_,
        );
        rt::check!(_cmp, V8_Fatal, c"shared_function_info->function_literal_id(kRelaxedLoad) == function_literal_id_");
        (*this).shared_function_info_ = shared_function_info;
    }

    pub unsafe fn ShouldEagerCompile(this: *const Self) -> bool {
        DeclarationScope::ShouldEagerCompile(Self::scope(this))
    }

    pub unsafe fn SetShouldEagerCompile(this: *mut Self) {
        DeclarationScope::set_should_eager_compile(Self::scope(this));
    }

    pub unsafe fn AllowsLazyCompilation(this: *mut Self) -> bool {
        DeclarationScope::AllowsLazyCompilation(Self::scope(this))
    }

    pub unsafe fn start_position(this: *const Self) -> i32 { Scope::start_position(Self::scope(this) as *const Scope) }

    pub unsafe fn end_position(this: *const Self) -> i32 { Scope::end_position(Self::scope(this) as *const Scope) }

    pub unsafe fn is_hoisted_in_context(this: *const Self) -> bool {
        Scope::is_hoisted_in_context((*this).scope_ as *const Scope)
    }

    pub unsafe fn language_mode(this: *const Self) -> LanguageMode {
        Scope::language_mode(Self::scope(this) as *const Scope)
    }

    pub unsafe fn kind(this: *const Self) -> FunctionKind { DeclarationScope::function_kind(Self::scope(this)) }

    pub unsafe fn GetDebugName(this: *const Self) -> unique_ptr_i8_array {
        let mut cons_string = std::ptr::null::<AstConsString>();
        if !(*this).raw_name_.is_null() && !AstConsString::IsEmpty((*this).raw_name_) {
            cons_string = (*this).raw_name_;
        } else if !(*this).raw_inferred_name_.is_null() && !AstConsString::IsEmpty((*this).raw_inferred_name_) {
            cons_string = (*this).raw_inferred_name_;
        } else if !(*this).shared_function_info_.base.is_null() {
            return String_::ToCString(
                SharedFunctionInfo::inferred_name((*this).shared_function_info_.op_arrow().op_arrow()).op_arrow(),
                std::ptr::null_mut::<usize>(),
            );
        } else {
            let empty_str = rt::operator_new(size_of::<[i8; 1]>()) as *mut i8;
            *empty_str.add(0) = 0;
            return unique_ptr_i8_array::new_i8_ptr_496f(empty_str);
        }
        // TODO(rmcilroy): Deal with two-character strings.
        let mut result_vec = vector_i8::new();
        let _result_vec = rt::guard(&raw mut result_vec);
        let mut strings = rt::room!(forward_list_const_AstRawString_ptr);
        AstConsString::ToRawStrings(&raw mut strings, cons_string);
        let _strings = rt::guard(&raw mut strings);
        let mut begin_1 = forward_list_const_AstRawString_ptr::begin(&raw mut strings);
        let end_1 = forward_list_const_AstRawString_ptr::end(&raw mut strings);
        while op_ne___forward_list_iterator_c8a0_ref(begin_1, end_1) {
            let string = *__forward_list_iterator_c8a0::op_deref(&raw const begin_1);
            if !AstRawString::is_one_byte(string) {
                break;
            }
            let mut i: i32 = 0;
            while i < AstRawString::length(string) {
                vector_i8::__Cr_push_back_i8_ref_99950(
                    &raw mut result_vec,
                    &mut (*AstRawString::raw_data(string).offset(i as isize) as i8),
                );
                i = i.wrapping_add(1);
            }
            __forward_list_iterator_c8a0::op_inc(&raw mut begin_1);
        }
        let n_2 = vector_i8::size(&raw const result_vec).wrapping_add(1);
        let mut result =
            unique_ptr_i8_array::new_i8_ptr_496f(rt::operator_new(rt::array_size::<i8>(n_2, 0)) as *mut i8);
        let _result = rt::guard(&raw mut result);
        if vector_i8::size(&raw const result_vec) != 0 {
            rt::memcpy(
                result.get() as *mut rt::c_void,
                vector_i8::data(&raw mut result_vec) as *const rt::c_void,
                vector_i8::size(&raw const result_vec),
            );
        }
        *result.op_index(vector_i8::size(&raw const result_vec)) = 0;
        _result.forget();
        result
    }

    pub unsafe fn private_name_lookup_skips_outer_class(this: *const Self) -> bool {
        Scope::private_name_lookup_skips_outer_class(Self::scope(this) as *const Scope)
    }

    pub unsafe fn class_scope_has_private_brand(this: *const Self) -> bool {
        DeclarationScope::class_scope_has_private_brand(Self::scope(this))
    }

    pub unsafe fn set_class_scope_has_private_brand(this: *mut Self, value: bool) {
        DeclarationScope::set_class_scope_has_private_brand(Self::scope(this), value);
    }
}

impl ObjectLiteralProperty {
    pub unsafe fn ctor(
        this: *mut Self,
        key: *mut Expression,
        value: *mut Expression,
        kind: ObjectLiteralProperty_Kind,
        is_computed_name: bool,
    ) {
        *(this as *mut LiteralProperty) = LiteralProperty::new(key, value, is_computed_name);
        (*this).kind_ = kind;
        (*this).emit_store_ = true;
        (*this).is_first_instance_of_key_ = true;
        (*this).is_complementary_accessor_candidate_ = false;
        (*this).value_index_ = -1;
    }

    pub unsafe fn ctor_AstValueFactory_ptr(
        this: *mut Self,
        ast_value_factory: *mut AstValueFactory,
        key: *mut Expression,
        value: *mut Expression,
        is_computed_name: bool,
    ) {
        *(this as *mut LiteralProperty) = LiteralProperty::new(key, value, is_computed_name);
        (*this).emit_store_ = true;
        (*this).is_first_instance_of_key_ = true;
        (*this).is_complementary_accessor_candidate_ = false;
        (*this).value_index_ = -1;
        if !is_computed_name
            && (*AstNode::AsLiteral(key as *mut AstNode)).IsRawString()
            && Literal::AsRawString(AstNode::AsLiteral(key as *mut AstNode))
                == AstValueFactory::proto_string(ast_value_factory)
        {
            (*this).kind_ = Self::PROTOTYPE;
        } else if !AstNode::AsMaterializedLiteral((*this).base.value_ as *mut AstNode).is_null() {
            (*this).kind_ = Self::MATERIALIZED_LITERAL;
        } else if (*(*this).base.value_).base.IsLiteral() {
            (*this).kind_ = Self::CONSTANT;
        } else {
            (*this).kind_ = Self::COMPUTED;
        }
    }
}

impl LiteralProperty {
    pub unsafe fn NeedsSetFunctionName(this: *const Self) -> bool {
        (*this).is_computed_name()
            && (Expression::IsAnonymousFunctionDefinition((*this).value_)
                || Expression::IsConciseMethodDefinition((*this).value_)
                || Expression::IsAccessorFunctionDefinition((*this).value_))
    }
}

impl ClassLiteralProperty {
    pub unsafe fn ctor(
        this: *mut Self,
        key: *mut Expression,
        value: *mut Expression,
        kind: ClassLiteralProperty_Kind,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) {
        *(this as *mut LiteralProperty) = LiteralProperty::new(key, value, is_computed_name);
        (*this).kind_ = kind;
        (*this).is_static_ = is_static;
        (*this).is_private_ = is_private;
        (*this).private_or_computed_name_proxy_ = std::ptr::null_mut::<VariableProxy>();
    }

    pub unsafe fn ctor_AutoAccessorInfo_ptr(
        this: *mut Self,
        key: *mut Expression,
        value: *mut Expression,
        info: *mut AutoAccessorInfo,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) {
        *(this as *mut LiteralProperty) = LiteralProperty::new(key, value, is_computed_name);
        (*this).kind_ = Self::AUTO_ACCESSOR;
        (*this).is_static_ = is_static;
        (*this).is_private_ = is_private;
        *(*this).auto_accessor_info_() = info;
    }
}

impl ObjectLiteralProperty {
    pub unsafe fn IsCompileTimeValue(this: *const Self) -> bool {
        (*this).kind_ == Self::CONSTANT
            || ((*this).kind_ == Self::MATERIALIZED_LITERAL && Expression::IsCompileTimeValue((*this).base.value_))
    }

    pub unsafe fn set_emit_store(this: *mut Self, emit_store: bool) { (*this).emit_store_ = emit_store; }

    pub unsafe fn emit_store(this: *const Self) -> bool { (*this).emit_store_ }
}

impl ObjectLiteral {
    pub unsafe fn CalculateEmitStore(this: *mut Self, zone: *mut Zone) {
        let GETTER: ObjectLiteralProperty_Kind = ObjectLiteralProperty::GETTER;
        let SETTER: ObjectLiteralProperty_Kind = ObjectLiteralProperty::SETTER;
        let mut table = rt::room!(TemplateHashMapImpl_Literal_ptr_i32_fa46);
        TemplateHashMapImpl_Literal_ptr_i32_fa46::ctor(
            &raw mut table,
            TemplateHashMapImpl_void_ptr_3292::kDefaultHashMapCapacity,
            HashEqualityThenKeyMatcher_Literal_ptr_fn::new(Some(Literal::Match)),
            ZoneAllocationPolicy::new_Zone_ptr(zone),
        );
        // We iterate backwards, so the first property we see is the last one in
        // source order.
        let mut i: i32 = ZoneList_ObjectLiteralProperty_ptr::length(Self::properties(this)).wrapping_sub(1);
        while i >= 0 {
            'next: {
                let property = *ZoneList_ObjectLiteralProperty_ptr::at(Self::properties(this), i);
                if (*property).base.is_computed_name() {
                    break 'next;
                }
                if ObjectLiteralProperty::IsPrototype(property) {
                    break 'next;
                }
                let literal = AstNode::AsLiteral((*property).base.key() as *mut AstNode);
                let hash = Literal::Hash(literal);
                let entry = TemplateHashMapImpl_Literal_ptr_i32_fa46::LookupOrInsert_Lambda(
                    &raw mut table,
                    &raw const literal,
                    hash,
                    &ObjectLiteral_CalculateEmitStore_Lambda { _empty: 0 },
                );
                if (*entry).value == -1 {
                    // First time we see this key (it's the last property in the literal).
                    (*entry).value = i;
                    ObjectLiteralProperty::set_last_instance_index(property, i);
                } else {
                    let previous_index = (*entry).value;
                    let previous_prop = *ZoneList_ObjectLiteralProperty_ptr::at(Self::properties(this), previous_index);
                    let last_index = ObjectLiteralProperty::last_instance_index(previous_prop);
                    let mut is_candidate = false;
                    if last_index == previous_index {
                        // This is the first duplicate we've found for this key. previous_prop
                        // is the absolute last instance in source order.
                        is_candidate = ObjectLiteralProperty::kind(previous_prop) == GETTER
                            || ObjectLiteralProperty::kind(previous_prop) == SETTER;
                    } else {
                        is_candidate = ObjectLiteralProperty::is_complementary_accessor_candidate(previous_prop);
                    }
                    if is_candidate {
                        let last_prop = *ZoneList_ObjectLiteralProperty_ptr::at(Self::properties(this), last_index);
                        let last_kind = ObjectLiteralProperty::kind(last_prop);
                        let complementary_accessors: bool = (ObjectLiteralProperty::kind(property) == GETTER
                            && last_kind == SETTER)
                            || (ObjectLiteralProperty::kind(property) == SETTER && last_kind == GETTER);
                        if !complementary_accessors {
                            ObjectLiteralProperty::set_emit_store(property, false);
                            // If this duplicate is the same kind of accessor as the last one,
                            // it doesn't shield earlier properties, so we propagate the bit.
                            //
                            // Example: { get x(){}_1, set x(){}, get x(){}_2 }
                            // Here [get x]_2 is the last instance. When we see [set x], we
                            // don't propagate the bit, so that [get x]_1 is later disabled
                            // because it's a redundant getter.
                            //
                            // However, in { get x(){}_1, set x(){}_1, set x(){}_2 }, when we see
                            // [set x]_1, it matches the last instance's kind (SETTER), so we
                            // propagate the bit to [set x]_1 so that it can later pair with
                            // [get x]_1.
                            if ObjectLiteralProperty::kind(property) == last_kind {
                                ObjectLiteralProperty::set_is_complementary_accessor_candidate(property, true);
                            }
                        }
                    } else {
                        // No accessor candidate, so this duplicate definitely doesn't need to
                        // emit a store.
                        ObjectLiteralProperty::set_emit_store(property, false);
                    }
                    // Transition the previous instance. It's no longer the first instance.
                    ObjectLiteralProperty::set_is_first_instance_of_key(previous_prop, false);
                    ObjectLiteralProperty::set_last_instance_index(property, last_index);
                    (*entry).value = i;
                }
            }
            i = i.wrapping_sub(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectLiteral_CalculateEmitStore_Lambda {
    pub _empty: u8,
}

impl ObjectLiteral_CalculateEmitStore_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> i32 { -1 }
}

impl ObjectLiteralBoilerplateBuilder {
    pub unsafe fn ComputeFlags(this: *const Self) -> i32 {
        let mut flags: i32 = (*this).base.ComputeFlags();
        if Self::fast_elements(this) {
            flags |= ObjectLiteral::kFastElements as i32;
        }
        if Self::has_null_prototype(this) {
            flags |= ObjectLiteral::kHasNullPrototype as i32;
        }
        flags
    }

    pub unsafe fn InitFlagsForPendingNullPrototype(this: *mut Self, mut i: i32) {
        // We still check for __proto__:null after computed property names.
        while i < ZoneList_ObjectLiteralProperty_ptr::length(Self::properties(this)) {
            if ObjectLiteralProperty::IsNullPrototype(*ZoneList_ObjectLiteralProperty_ptr::at(
                Self::properties(this),
                i,
            )) {
                Self::set_has_null_protoype(this, true);
                break;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn EncodeLiteralType(this: *mut Self) -> i32 {
        let mut flags = AggregateLiteral::kNoFlags as i32;
        if Self::fast_elements(this) {
            flags |= ObjectLiteral::kFastElements as i32;
        }
        if Self::has_null_prototype(this) {
            flags |= ObjectLiteral::kHasNullPrototype as i32;
        }
        flags
    }

    pub unsafe fn InitDepthAndFlags(this: *mut Self) {
        if (*this).base.is_initialized() {
            return;
        }
        let mut is_simple: bool = true;
        let mut has_seen_prototype: bool = false;
        let mut needs_initial_allocation_site: bool = false;
        let mut depth_acc: LiteralBoilerplateBuilder_DepthKind = LiteralBoilerplateBuilder::kShallow;
        let mut nof_properties: u32 = 0;
        let mut elements: u32 = 0;
        let mut max_element_index: u32 = 0;
        let mut i: i32 = 0;
        'outer: while i < ZoneList_ObjectLiteralProperty_ptr::length(Self::properties(this)) {
            'next: {
                let property = *ZoneList_ObjectLiteralProperty_ptr::at(Self::properties(this), i);
                if ObjectLiteralProperty::IsPrototype(property) {
                    has_seen_prototype = true;
                    // __proto__:null has no side-effects and is set directly on the
                    // boilerplate.
                    if ObjectLiteralProperty::IsNullPrototype(property) {
                        Self::set_has_null_protoype(this, true);
                        break 'next;
                    }
                    is_simple = false;
                    break 'next;
                }
                if nof_properties == (*this).boilerplate_properties_ {
                    is_simple = false;
                    if !has_seen_prototype {
                        Self::InitFlagsForPendingNullPrototype(this, i);
                    }
                    break 'outer;
                }
                let literal = AstNode::AsMaterializedLiteral((*property).base.value() as *mut AstNode);
                if !literal.is_null() {
                    LiteralBoilerplateBuilder::InitDepthAndFlags(literal);
                    depth_acc = LiteralBoilerplateBuilder::kNotShallow;
                    needs_initial_allocation_site |= MaterializedLiteral::NeedsInitialAllocationSite(literal);
                }
                let key = AstNode::AsLiteral((*property).base.key() as *mut AstNode);
                let value: *mut Expression = (*property).base.value();
                let is_compile_time_value = Expression::IsCompileTimeValue(value);
                is_simple = is_simple && is_compile_time_value;
                // Keep track of the number of elements in the object literal and
                // the largest element index.  If the largest element index is
                // much larger than the number of elements, creating an object
                // literal with fast elements will be a waste of space.
                let mut element_index: u32 = 0;
                if Literal::AsArrayIndex(key, &raw mut element_index) {
                    max_element_index = element_index.max(max_element_index);
                    elements = elements.wrapping_add(1);
                }
                nof_properties = nof_properties.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        LiteralBoilerplateBuilder::set_depth(this as *mut LiteralBoilerplateBuilder, depth_acc);
        LiteralBoilerplateBuilder::set_is_simple(this as *mut LiteralBoilerplateBuilder, is_simple);
        LiteralBoilerplateBuilder::set_needs_initial_allocation_site(
            this as *mut LiteralBoilerplateBuilder,
            needs_initial_allocation_site,
        );
        Self::set_has_elements(this, elements > 0);
        Self::set_fast_elements(this, max_element_index <= 32 || 2u32.wrapping_mul(elements) >= max_element_index);
    }

    pub unsafe fn BuildBoilerplateDescription_Isolate(this: *mut Self, isolate: *mut Isolate) {
        if !(*this).boilerplate_description_.base.is_null() {
            return;
        }
        let mut backing_store_size: i32 = 0;
        let mut saw_computed_name: bool = false;
        let mut boilerplate_property_count: i32 = 0;
        let mut i: i32 = 0;
        while i < ZoneList_ObjectLiteralProperty_ptr::length(Self::properties(this)) {
            'next: {
                let mut property = *ZoneList_ObjectLiteralProperty_ptr::at(Self::properties(this), i);
                if ObjectLiteralProperty::IsPrototype(property) {
                    break 'next;
                }
                if (*property).base.is_computed_name() {
                    saw_computed_name = true;
                    backing_store_size = backing_store_size.wrapping_add(1);
                    break 'next;
                }
                let mut key = AstNode::AsLiteral((*property).base.key() as *mut AstNode);
                if saw_computed_name {
                    if Literal::IsPropertyName(key) {
                        backing_store_size = backing_store_size.wrapping_add(1);
                    }
                    break 'next;
                }
                if ObjectLiteralProperty::is_first_instance_of_key(property) {
                    boilerplate_property_count = boilerplate_property_count.wrapping_add(1);
                    if Literal::IsPropertyName(key) {
                        backing_store_size = backing_store_size.wrapping_add(1);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        let boilerplate_description = FactoryBase_Factory::NewObjectBoilerplateDescription(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            boilerplate_property_count as u32,
            backing_store_size as u32,
        );
        let mut position: i32 = 0;
        let mut i: i32 = 0;
        'outer: while i < ZoneList_ObjectLiteralProperty_ptr::length(Self::properties(this)) {
            'next: {
                let mut property = *ZoneList_ObjectLiteralProperty_ptr::at(Self::properties(this), i);
                if ObjectLiteralProperty::IsPrototype(property) {
                    break 'next;
                }
                if (*property).base.is_computed_name() {
                    break 'outer;
                }
                if ObjectLiteralProperty::emit_store(property) {
                    if !ObjectLiteralProperty::is_first_instance_of_key(property) {
                        break 'next;
                    }
                } else {
                    if !ObjectLiteralProperty::is_first_instance_of_key(property) {
                        break 'next;
                    }
                    property = *ZoneList_ObjectLiteralProperty_ptr::at(
                        Self::properties(this),
                        ObjectLiteralProperty::last_instance_index(property),
                    );
                }
                let m_literal = AstNode::AsMaterializedLiteral((*property).base.value() as *mut AstNode);
                if !m_literal.is_null() {
                    LiteralBoilerplateBuilder::BuildConstants_Isolate(
                        this as *mut LiteralBoilerplateBuilder,
                        isolate,
                        m_literal,
                    );
                }
                // Add CONSTANT and COMPUTED properties to boilerplate. Use the
                // 'uninitialized' Oddball for COMPUTED properties, the real value is filled
                // in at runtime. The enumeration order is maintained.
                let key_literal = AstNode::AsLiteral((*property).base.key() as *mut AstNode);
                let mut element_index: u32 = 0;
                let mut key = DirectHandle_30d8::new();
                if Literal::AsArrayIndex(key_literal, &raw mut element_index) {
                    key = DirectHandle_30d8::new_Number(FactoryBase_Factory::NewNumberFromUint_1(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        element_index,
                    ));
                } else {
                    key = DirectHandle_30d8::new_InternalizedString(AstRawString::string(Literal::AsRawPropertyName(
                        key_literal,
                    )));
                }
                let value = LiteralBoilerplateBuilder::GetBoilerplateValue_Isolate((*property).base.value(), isolate);
                ObjectBoilerplateDescription::set_key_value(
                    boilerplate_description.op_arrow().op_arrow(),
                    position,
                    key.op_deref(),
                    value.op_deref(),
                );
                position = position.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        ObjectBoilerplateDescription::set_flags(
            boilerplate_description.op_arrow().op_arrow(),
            Self::EncodeLiteralType(this),
        );
        (*this).boilerplate_description_ = boilerplate_description;
    }

    pub unsafe fn BuildBoilerplateDescription_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate) {
        if !(*this).boilerplate_description_.base.is_null() {
            return;
        }
        let mut backing_store_size: i32 = 0;
        let mut saw_computed_name: bool = false;
        let mut boilerplate_property_count: i32 = 0;
        let mut i: i32 = 0;
        while i < ZoneList_ObjectLiteralProperty_ptr::length(Self::properties(this)) {
            'next: {
                let mut property = *ZoneList_ObjectLiteralProperty_ptr::at(Self::properties(this), i);
                if ObjectLiteralProperty::IsPrototype(property) {
                    break 'next;
                }
                if (*property).base.is_computed_name() {
                    saw_computed_name = true;
                    backing_store_size = backing_store_size.wrapping_add(1);
                    break 'next;
                }
                let mut key = AstNode::AsLiteral((*property).base.key() as *mut AstNode);
                if saw_computed_name {
                    if Literal::IsPropertyName(key) {
                        backing_store_size = backing_store_size.wrapping_add(1);
                    }
                    break 'next;
                }
                if ObjectLiteralProperty::is_first_instance_of_key(property) {
                    boilerplate_property_count = boilerplate_property_count.wrapping_add(1);
                    if Literal::IsPropertyName(key) {
                        backing_store_size = backing_store_size.wrapping_add(1);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        let boilerplate_description = FactoryBase_LocalFactory::NewObjectBoilerplateDescription(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            boilerplate_property_count as u32,
            backing_store_size as u32,
        );
        let mut position: i32 = 0;
        let mut i: i32 = 0;
        'outer: while i < ZoneList_ObjectLiteralProperty_ptr::length(Self::properties(this)) {
            'next: {
                let mut property = *ZoneList_ObjectLiteralProperty_ptr::at(Self::properties(this), i);
                if ObjectLiteralProperty::IsPrototype(property) {
                    break 'next;
                }
                if (*property).base.is_computed_name() {
                    break 'outer;
                }
                if ObjectLiteralProperty::emit_store(property) {
                    if !ObjectLiteralProperty::is_first_instance_of_key(property) {
                        break 'next;
                    }
                } else {
                    if !ObjectLiteralProperty::is_first_instance_of_key(property) {
                        break 'next;
                    }
                    property = *ZoneList_ObjectLiteralProperty_ptr::at(
                        Self::properties(this),
                        ObjectLiteralProperty::last_instance_index(property),
                    );
                }
                let m_literal = AstNode::AsMaterializedLiteral((*property).base.value() as *mut AstNode);
                if !m_literal.is_null() {
                    LiteralBoilerplateBuilder::BuildConstants_LocalIsolate(
                        this as *mut LiteralBoilerplateBuilder,
                        isolate,
                        m_literal,
                    );
                }
                // Add CONSTANT and COMPUTED properties to boilerplate. Use the
                // 'uninitialized' Oddball for COMPUTED properties, the real value is filled
                // in at runtime. The enumeration order is maintained.
                let key_literal = AstNode::AsLiteral((*property).base.key() as *mut AstNode);
                let mut element_index: u32 = 0;
                let mut key = DirectHandle_30d8::new();
                if Literal::AsArrayIndex(key_literal, &raw mut element_index) {
                    key = DirectHandle_30d8::new_Number(FactoryBase_LocalFactory::NewNumberFromUint_1(
                        LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                        element_index,
                    ));
                } else {
                    key = DirectHandle_30d8::new_InternalizedString(AstRawString::string(Literal::AsRawPropertyName(
                        key_literal,
                    )));
                }
                let value =
                    LiteralBoilerplateBuilder::GetBoilerplateValue_LocalIsolate((*property).base.value(), isolate);
                ObjectBoilerplateDescription::set_key_value(
                    boilerplate_description.op_arrow().op_arrow(),
                    position,
                    key.op_deref(),
                    value.op_deref(),
                );
                position = position.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        ObjectBoilerplateDescription::set_flags(
            boilerplate_description.op_arrow().op_arrow(),
            Self::EncodeLiteralType(this),
        );
        (*this).boilerplate_description_ = boilerplate_description;
    }

    pub unsafe fn IsFastCloningSupported(this: *const Self) -> bool {
        // The CreateShallowObjectLiteratal builtin doesn't copy elements, and object
        // literals don't support copy-on-write (COW) elements for now.
        // TODO(mvstanton): make object literals support COW elements.
        Self::fast_elements(this)
            && (*this).base.is_shallow()
            && Self::properties_count(this) <= ConstructorBuiltins::kMaximumClonedShallowObjectProperties
    }
}

impl LiteralBoilerplateBuilder {
    // static
    pub unsafe fn GetBoilerplateValue_Isolate(
        expression: *mut Expression,
        isolate: *mut Isolate,
    ) -> DirectHandle_Object {
        if (*expression).base.IsLiteral() {
            return Literal::BuildValue_Isolate(AstNode::AsLiteral(expression as *mut AstNode), isolate);
        }
        if Expression::IsCompileTimeValue(expression) {
            if (*expression).base.IsObjectLiteral() {
                let object_literal = AstNode::AsObjectLiteral(expression as *mut AstNode);
                return DirectHandle_Object::new_ObjectBoilerplateDescription(
                    ObjectLiteralBoilerplateBuilder::boilerplate_description(ObjectLiteral::builder(object_literal)),
                );
            } else {
                let array_literal = AstNode::AsArrayLiteral(expression as *mut AstNode);
                return DirectHandle_Object::new_ArrayBoilerplateDescription(
                    ArrayLiteralBoilerplateBuilder::boilerplate_description(ArrayLiteral::builder(array_literal)),
                );
            }
        }
        DirectHandle_Object::new_UninitializedHole(FactoryBase_Factory::uninitialized_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ))
    }

    pub unsafe fn GetBoilerplateValue_LocalIsolate(
        expression: *mut Expression,
        isolate: *mut LocalIsolate,
    ) -> DirectHandle_Object {
        if (*expression).base.IsLiteral() {
            return Literal::BuildValue_LocalIsolate(AstNode::AsLiteral(expression as *mut AstNode), isolate);
        }
        if Expression::IsCompileTimeValue(expression) {
            if (*expression).base.IsObjectLiteral() {
                let object_literal = AstNode::AsObjectLiteral(expression as *mut AstNode);
                return DirectHandle_Object::new_ObjectBoilerplateDescription(
                    ObjectLiteralBoilerplateBuilder::boilerplate_description(ObjectLiteral::builder(object_literal)),
                );
            } else {
                let array_literal = AstNode::AsArrayLiteral(expression as *mut AstNode);
                return DirectHandle_Object::new_ArrayBoilerplateDescription(
                    ArrayLiteralBoilerplateBuilder::boilerplate_description(ArrayLiteral::builder(array_literal)),
                );
            }
        }
        DirectHandle_Object::new_UninitializedHole(FactoryBase_LocalFactory::uninitialized_value(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
        ))
    }
}

impl ArrayLiteralBoilerplateBuilder {
    pub unsafe fn InitDepthAndFlags(this: *mut Self) {
        if (*this).base.is_initialized() {
            return;
        }
        let constants_length: i32 = if (*this).first_spread_index_ >= 0 {
            (*this).first_spread_index_
        } else {
            ZoneList_Expression_ptr::length((*this).values_)
        };
        // Fill in the literals.
        let mut is_simple: bool = (*this).first_spread_index_ < 0;
        let mut is_holey: bool = false;
        let mut kind: ElementsKind = FIRST_FAST_ELEMENTS_KIND;
        let mut depth_acc: LiteralBoilerplateBuilder_DepthKind = LiteralBoilerplateBuilder::kShallow;
        let mut array_index: i32 = 0;
        while array_index < constants_length {
            let element = *ZoneList_Expression_ptr::at((*this).values_, array_index);
            let materialized_literal = AstNode::AsMaterializedLiteral(element as *mut AstNode);
            if !materialized_literal.is_null() {
                LiteralBoilerplateBuilder::InitDepthAndFlags(materialized_literal);
                depth_acc = LiteralBoilerplateBuilder::kNotShallow;
            }
            if !Expression::IsCompileTimeValue(element) {
                is_simple = false;
            } else {
                let literal = AstNode::AsLiteral(element as *mut AstNode);
                if literal.is_null() {
                    kind = PACKED_ELEMENTS;
                } else {
                    match (*literal).type_() {
                        Literal::kTheHole => {
                            is_holey = true;
                        }
                        Literal::kHeapNumber => {
                            if kind == PACKED_SMI_ELEMENTS {
                                kind = PACKED_DOUBLE_ELEMENTS;
                            }
                        }
                        Literal::kSmi => {}
                        Literal::kBigInt
                        | Literal::kString
                        | Literal::kConsString
                        | Literal::kBoolean
                        | Literal::kUndefined
                        | Literal::kNull => {
                            kind = PACKED_ELEMENTS;
                        }
                        _ => {}
                    }
                }
            }
            array_index = array_index.wrapping_add(1);
        }
        if is_holey {
            kind = GetHoleyElementsKind(kind);
        }
        LiteralBoilerplateBuilder::set_depth(this as *mut LiteralBoilerplateBuilder, depth_acc);
        LiteralBoilerplateBuilder::set_is_simple(this as *mut LiteralBoilerplateBuilder, is_simple);
        LiteralBoilerplateBuilder::set_boilerplate_descriptor_kind(this as *mut LiteralBoilerplateBuilder, kind);
        // Array literals always need an initial allocation site to properly track
        // elements transitions.
        LiteralBoilerplateBuilder::set_needs_initial_allocation_site(this as *mut LiteralBoilerplateBuilder, true);
    }

    pub unsafe fn BuildBoilerplateDescription_Isolate(this: *mut Self, isolate: *mut Isolate) {
        if !(*this).boilerplate_description_.base.is_null() {
            return;
        }
        let constants_length: i32 = if (*this).first_spread_index_ >= 0 {
            (*this).first_spread_index_
        } else {
            ZoneList_Expression_ptr::length((*this).values_)
        };
        let kind: ElementsKind = (*this).base.boilerplate_descriptor_kind();
        let use_doubles = IsDoubleElementsKind(kind);
        let mut elements = DirectHandle_FixedArrayBase::new();
        if use_doubles {
            elements = DirectHandle_FixedArrayBase::new_FixedArrayBase(FactoryBase_Factory::NewFixedDoubleArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                constants_length as u32,
                allocation_type::kOld,
            ));
        } else {
            elements = DirectHandle_FixedArrayBase::new_FixedArray(FactoryBase_Factory::NewFixedArrayWithHoles(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                constants_length as u32,
                allocation_type::kOld,
            ));
        }
        // Fill in the literals.
        let mut array_index: i32 = 0;
        while array_index < constants_length {
            'next: {
                let element = *ZoneList_Expression_ptr::at((*this).values_, array_index);
                if use_doubles {
                    let literal = AstNode::AsLiteral(element as *mut AstNode);
                    if !literal.is_null() && (*literal).type_() as i32 == Literal::kTheHole as i32 {
                        FixedDoubleArray::set_the_hole(
                            Cast_FixedDoubleArray_e8c4(elements.op_deref(), SourceLocation::CurrentIfDebug())
                                .op_arrow(),
                            array_index as u32,
                        );
                    } else if !literal.is_null() && (*literal).IsNumber() {
                        FixedDoubleArray::set(
                            Cast_FixedDoubleArray_e8c4(elements.op_deref(), SourceLocation::CurrentIfDebug())
                                .op_arrow(),
                            array_index as u32,
                            (*literal).AsNumber(),
                        );
                    } else {
                        FixedDoubleArray::set(
                            Cast_FixedDoubleArray_e8c4(elements.op_deref(), SourceLocation::CurrentIfDebug())
                                .op_arrow(),
                            array_index as u32,
                            0.0,
                        );
                    }
                } else {
                    let m_literal = AstNode::AsMaterializedLiteral(element as *mut AstNode);
                    if !m_literal.is_null() {
                        LiteralBoilerplateBuilder::BuildConstants_Isolate(
                            this as *mut LiteralBoilerplateBuilder,
                            isolate,
                            m_literal,
                        );
                    }
                    // New handle scope here, needs to be after BuildConstants().
                    let _scope = rt::scoped(HandleScope::new(isolate));
                    let mut boilerplate_value: Tagged_Object =
                        LiteralBoilerplateBuilder::GetBoilerplateValue_Isolate(element, isolate).op_deref();
                    // We shouldn't allocate after creating the boilerplate value.
                    if IsTheHole(boilerplate_value) {
                        break 'next;
                    }
                    if IsUninitializedHole(boilerplate_value) {
                        Tagged_Object::op_assign(&raw mut boilerplate_value, Smi::zero().base);
                    }
                    TaggedArrayBase_FixedArray_Object::set(
                        Cast_FixedArray_FixedArrayBase_Tagged(elements.op_deref(), SourceLocation::CurrentIfDebug())
                            .op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        array_index as u32,
                        boilerplate_value,
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                }
            }
            array_index = array_index.wrapping_add(1);
        }
        // Simple and shallow arrays can be lazily copied, we transform the
        // elements array to a copy-on-write array.
        if (*this).base.is_simple()
            && (*this).base.depth() as i32 == LiteralBoilerplateBuilder::kShallow as i32
            && array_index > 0
            && IsSmiOrObjectElementsKind(kind)
        {
            HeapObject::set_map_safe_transition_Isolate(
                elements.op_arrow().op_arrow().op_arrow() as *mut HeapObject,
                isolate,
                Tagged_Map::new_ReadOnly_Map(ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_cow_array_map()),
                kReleaseStore,
            );
        }
        (*this).boilerplate_description_ = FactoryBase_Factory::NewArrayBoilerplateDescription(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            kind,
            elements,
        );
    }

    pub unsafe fn BuildBoilerplateDescription_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate) {
        if !(*this).boilerplate_description_.base.is_null() {
            return;
        }
        let constants_length: i32 = if (*this).first_spread_index_ >= 0 {
            (*this).first_spread_index_
        } else {
            ZoneList_Expression_ptr::length((*this).values_)
        };
        let kind: ElementsKind = (*this).base.boilerplate_descriptor_kind();
        let use_doubles = IsDoubleElementsKind(kind);
        let mut elements = DirectHandle_FixedArrayBase::new();
        if use_doubles {
            elements = DirectHandle_FixedArrayBase::new_FixedArrayBase(FactoryBase_LocalFactory::NewFixedDoubleArray(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                constants_length as u32,
                allocation_type::kOld,
            ));
        } else {
            elements = DirectHandle_FixedArrayBase::new_FixedArray(FactoryBase_LocalFactory::NewFixedArrayWithHoles(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                constants_length as u32,
                allocation_type::kOld,
            ));
        }
        // Fill in the literals.
        let mut array_index: i32 = 0;
        while array_index < constants_length {
            'next: {
                let element = *ZoneList_Expression_ptr::at((*this).values_, array_index);
                if use_doubles {
                    let literal = AstNode::AsLiteral(element as *mut AstNode);
                    if !literal.is_null() && (*literal).type_() as i32 == Literal::kTheHole as i32 {
                        FixedDoubleArray::set_the_hole(
                            Cast_FixedDoubleArray_e8c4(elements.op_deref(), SourceLocation::CurrentIfDebug())
                                .op_arrow(),
                            array_index as u32,
                        );
                    } else if !literal.is_null() && (*literal).IsNumber() {
                        FixedDoubleArray::set(
                            Cast_FixedDoubleArray_e8c4(elements.op_deref(), SourceLocation::CurrentIfDebug())
                                .op_arrow(),
                            array_index as u32,
                            (*literal).AsNumber(),
                        );
                    } else {
                        FixedDoubleArray::set(
                            Cast_FixedDoubleArray_e8c4(elements.op_deref(), SourceLocation::CurrentIfDebug())
                                .op_arrow(),
                            array_index as u32,
                            0.0,
                        );
                    }
                } else {
                    let m_literal = AstNode::AsMaterializedLiteral(element as *mut AstNode);
                    if !m_literal.is_null() {
                        LiteralBoilerplateBuilder::BuildConstants_LocalIsolate(
                            this as *mut LiteralBoilerplateBuilder,
                            isolate,
                            m_literal,
                        );
                    }
                    // New handle scope here, needs to be after BuildConstants().
                    let mut scope = rt::room!(LocalHandleScope);
                    LocalHandleScope::ctor_LocalIsolate_ptr(&raw mut scope, isolate);
                    let _scope = rt::guard(&raw mut scope);
                    let mut boilerplate_value: Tagged_Object =
                        LiteralBoilerplateBuilder::GetBoilerplateValue_LocalIsolate(element, isolate).op_deref();
                    // We shouldn't allocate after creating the boilerplate value.
                    if IsTheHole(boilerplate_value) {
                        break 'next;
                    }
                    if IsUninitializedHole(boilerplate_value) {
                        Tagged_Object::op_assign(&raw mut boilerplate_value, Smi::zero().base);
                    }
                    TaggedArrayBase_FixedArray_Object::set(
                        Cast_FixedArray_FixedArrayBase_Tagged(elements.op_deref(), SourceLocation::CurrentIfDebug())
                            .op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        array_index as u32,
                        boilerplate_value,
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                }
            }
            array_index = array_index.wrapping_add(1);
        }
        // Simple and shallow arrays can be lazily copied, we transform the
        // elements array to a copy-on-write array.
        if (*this).base.is_simple()
            && (*this).base.depth() as i32 == LiteralBoilerplateBuilder::kShallow as i32
            && array_index > 0
            && IsSmiOrObjectElementsKind(kind)
        {
            HeapObject::set_map_safe_transition_LocalIsolate(
                elements.op_arrow().op_arrow().op_arrow() as *mut HeapObject,
                isolate,
                Tagged_Map::new_ReadOnly_Map(ReadOnlyRoots::new_LocalIsolate_ptr(isolate).fixed_cow_array_map()),
                kReleaseStore,
            );
        }
        (*this).boilerplate_description_ = FactoryBase_LocalFactory::NewArrayBoilerplateDescription(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            kind,
            elements,
        );
    }

    pub unsafe fn IsFastCloningSupported(this: *const Self) -> bool {
        (*this).base.depth() as i32 <= LiteralBoilerplateBuilder::kShallow as i32
            && ZoneList_Expression_ptr::length((*this).values_)
                <= ConstructorBuiltins::kMaximumClonedShallowArrayElements
    }
}

impl MaterializedLiteral {
    pub unsafe fn IsSimple(this: *const Self) -> bool {
        if (*this).base.base.IsArrayLiteral() {
            return (*ArrayLiteral::builder_const(AstNode::AsArrayLiteral_const(&raw const (*this).base.base)))
                .base
                .is_simple();
        }
        if (*this).base.base.IsObjectLiteral() {
            return (*ObjectLiteral::builder_const(AstNode::AsObjectLiteral_const(&raw const (*this).base.base)))
                .base
                .is_simple();
        }
        false
    }
}

impl LiteralBoilerplateBuilder {
    // static
    pub unsafe fn InitDepthAndFlags(expr: *mut MaterializedLiteral) {
        if (*expr).base.base.IsArrayLiteral() {
            ArrayLiteralBoilerplateBuilder::InitDepthAndFlags(ArrayLiteral::builder(AstNode::AsArrayLiteral(
                &raw mut (*expr).base.base,
            )));
            return;
        }
        if (*expr).base.base.IsObjectLiteral() {
            ObjectLiteralBoilerplateBuilder::InitDepthAndFlags(ObjectLiteral::builder(AstNode::AsObjectLiteral(
                &raw mut (*expr).base.base,
            )));
        }
    }
}

impl MaterializedLiteral {
    pub unsafe fn NeedsInitialAllocationSite(this: *mut Self) -> bool {
        if (*this).base.base.IsArrayLiteral() {
            return (*ArrayLiteral::builder(AstNode::AsArrayLiteral(&raw mut (*this).base.base)))
                .base
                .needs_initial_allocation_site();
        }
        if (*this).base.base.IsObjectLiteral() {
            return (*ObjectLiteral::builder(AstNode::AsObjectLiteral(&raw mut (*this).base.base)))
                .base
                .needs_initial_allocation_site();
        }
        false
    }
}

impl LiteralBoilerplateBuilder {
    pub unsafe fn BuildConstants_Isolate(this: *mut Self, isolate: *mut Isolate, expr: *mut MaterializedLiteral) {
        if (*expr).base.base.IsArrayLiteral() {
            ArrayLiteralBoilerplateBuilder::BuildBoilerplateDescription_Isolate(
                ArrayLiteral::builder(AstNode::AsArrayLiteral(&raw mut (*expr).base.base)),
                isolate,
            );
            return;
        }
        if (*expr).base.base.IsObjectLiteral() {
            ObjectLiteralBoilerplateBuilder::BuildBoilerplateDescription_Isolate(
                ObjectLiteral::builder(AstNode::AsObjectLiteral(&raw mut (*expr).base.base)),
                isolate,
            );
        }
    }

    pub unsafe fn BuildConstants_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        expr: *mut MaterializedLiteral,
    ) {
        if (*expr).base.base.IsArrayLiteral() {
            ArrayLiteralBoilerplateBuilder::BuildBoilerplateDescription_LocalIsolate(
                ArrayLiteral::builder(AstNode::AsArrayLiteral(&raw mut (*expr).base.base)),
                isolate,
            );
            return;
        }
        if (*expr).base.base.IsObjectLiteral() {
            ObjectLiteralBoilerplateBuilder::BuildBoilerplateDescription_LocalIsolate(
                ObjectLiteral::builder(AstNode::AsObjectLiteral(&raw mut (*expr).base.base)),
                isolate,
            );
        }
    }
}

impl GetTemplateObject {
    pub unsafe fn GetOrBuildDescription_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
    ) -> Handle_TemplateObjectDescription {
        let raw_strings_handle = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ZoneList_const_AstRawString_ptr::length(Self::raw_strings(this)) as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        let mut raw_and_cooked_match: bool = true;
        let raw_strings: Tagged_FixedArray = raw_strings_handle.op_deref();
        let raw_strings_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*raw_strings.op_arrow()).base.base,
        ));
        for i in 0..raw_strings_len {
            if *ZoneList_const_AstRawString_ptr::at(Self::raw_strings(this), i as i32)
                != *ZoneList_const_AstRawString_ptr::at(Self::cooked_strings(this), i as i32)
            {
                raw_and_cooked_match = false;
            }
            TaggedArrayBase_FixedArray_Object::set(
                raw_strings.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    AstRawString::string(*ZoneList_const_AstRawString_ptr::at(Self::raw_strings(this), i as i32))
                        .op_deref()
                        .base
                        .base,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        let mut cooked_strings_handle = raw_strings_handle;
        if !raw_and_cooked_match {
            cooked_strings_handle = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ZoneList_const_AstRawString_ptr::length(Self::cooked_strings(this)) as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            ));
            let cooked_strings: Tagged_FixedArray = cooked_strings_handle.op_deref();
            let cooked_strings_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*cooked_strings.op_arrow()).base.base,
            ));
            let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
            for i in 0..cooked_strings_len {
                if !(*ZoneList_const_AstRawString_ptr::at(Self::cooked_strings(this), i as i32)).is_null() {
                    TaggedArrayBase_FixedArray_Object::set(
                        cooked_strings.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        i,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            AstRawString::string(*ZoneList_const_AstRawString_ptr::at(
                                Self::cooked_strings(this),
                                i as i32,
                            ))
                            .op_deref()
                            .base
                            .base,
                        ),
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                } else {
                    TaggedArrayBase_FixedArray_Object::set(
                        cooked_strings.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        i,
                        Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base),
                        SKIP_WRITE_BARRIER,
                    );
                }
            }
        }
        FactoryBase_Factory::NewTemplateObjectDescription(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            raw_strings_handle,
            cooked_strings_handle,
        )
    }

    pub unsafe fn GetOrBuildDescription_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) -> Handle_TemplateObjectDescription {
        let raw_strings_handle = DirectHandle_FixedArray::new_FixedArray(FactoryBase_LocalFactory::NewFixedArray(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            ZoneList_const_AstRawString_ptr::length(Self::raw_strings(this)) as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        let mut raw_and_cooked_match: bool = true;
        let raw_strings: Tagged_FixedArray = raw_strings_handle.op_deref();
        let raw_strings_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*raw_strings.op_arrow()).base.base,
        ));
        for i in 0..raw_strings_len {
            if *ZoneList_const_AstRawString_ptr::at(Self::raw_strings(this), i as i32)
                != *ZoneList_const_AstRawString_ptr::at(Self::cooked_strings(this), i as i32)
            {
                raw_and_cooked_match = false;
            }
            TaggedArrayBase_FixedArray_Object::set(
                raw_strings.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(
                    AstRawString::string(*ZoneList_const_AstRawString_ptr::at(Self::raw_strings(this), i as i32))
                        .op_deref()
                        .base
                        .base,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        let mut cooked_strings_handle = raw_strings_handle;
        if !raw_and_cooked_match {
            cooked_strings_handle = DirectHandle_FixedArray::new_FixedArray(FactoryBase_LocalFactory::NewFixedArray(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                ZoneList_const_AstRawString_ptr::length(Self::cooked_strings(this)) as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            ));
            let cooked_strings: Tagged_FixedArray = cooked_strings_handle.op_deref();
            let cooked_strings_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*cooked_strings.op_arrow()).base.base,
            ));
            let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
            for i in 0..cooked_strings_len {
                if !(*ZoneList_const_AstRawString_ptr::at(Self::cooked_strings(this), i as i32)).is_null() {
                    TaggedArrayBase_FixedArray_Object::set(
                        cooked_strings.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        i,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            AstRawString::string(*ZoneList_const_AstRawString_ptr::at(
                                Self::cooked_strings(this),
                                i as i32,
                            ))
                            .op_deref()
                            .base
                            .base,
                        ),
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                } else {
                    TaggedArrayBase_FixedArray_Object::set(
                        cooked_strings.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        i,
                        Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base),
                        SKIP_WRITE_BARRIER,
                    );
                }
            }
        }
        FactoryBase_LocalFactory::NewTemplateObjectDescription(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            raw_strings_handle,
            cooked_strings_handle,
        )
    }
}

pub unsafe fn IsCommutativeOperationWithSmiLiteral(op: Token_Value) -> bool {
    // Add is not commutative due to potential for string addition.
    op == Token::kMul || op == Token::kBitAnd || op == Token::kBitOr || op == Token::kBitXor
}

// Check for the pattern: x + 1.
pub unsafe fn MatchSmiLiteralOperation(
    left: *mut Expression,
    right: *mut Expression,
    expr: *mut *mut Expression,
    literal: *mut Tagged_Smi,
) -> bool {
    if Expression::IsSmiLiteral(right) {
        *expr = left;
        *literal = (*AstNode::AsLiteral(right as *mut AstNode)).AsSmiLiteral();
        return true;
    }
    false
}

impl BinaryOperation {
    pub unsafe fn IsSmiLiteralOperation(
        this: *mut Self,
        subexpr: *mut *mut Expression,
        literal: *mut Tagged_Smi,
    ) -> bool {
        MatchSmiLiteralOperation((*this).left_, (*this).right_, subexpr, literal)
            || (IsCommutativeOperationWithSmiLiteral(Self::op(this))
                && MatchSmiLiteralOperation((*this).right_, (*this).left_, subexpr, literal))
    }
}

pub unsafe fn IsVoidOfLiteral(expr: *mut Expression) -> bool {
    let maybe_unary = AstNode::AsUnaryOperation(expr as *mut AstNode);
    !maybe_unary.is_null() && (*maybe_unary).op() == Token::kVoid && (*(*maybe_unary).expression()).base.IsLiteral()
}

pub unsafe fn MatchLiteralStrictCompareBoolean(
    left: *mut Expression,
    op: Token_Value,
    right: *mut Expression,
    expr: *mut *mut Expression,
    literal: *mut *mut Literal,
) -> bool {
    if Expression::IsBooleanLiteral(left) && op == Token::kEqStrict {
        *expr = right;
        *literal = AstNode::AsLiteral(left as *mut AstNode);
        return true;
    }
    false
}

impl CompareOperation {
    pub unsafe fn IsLiteralStrictCompareBoolean(
        this: *mut Self,
        expr: *mut *mut Expression,
        literal: *mut *mut Literal,
    ) -> bool {
        MatchLiteralStrictCompareBoolean((*this).left_, Self::op(this), (*this).right_, expr, literal)
            || MatchLiteralStrictCompareBoolean((*this).right_, Self::op(this), (*this).left_, expr, literal)
    }
}

// Check for the pattern: void <literal> equals <expression> or
// undefined equals <expression>
pub unsafe fn MatchLiteralCompareUndefined(
    left: *mut Expression,
    op: Token_Value,
    right: *mut Expression,
    expr: *mut *mut Expression,
) -> bool {
    if IsVoidOfLiteral(left) && Token::IsEqualityOp(op) {
        *expr = right;
        return true;
    }
    if Expression::IsUndefinedLiteral(left) && Token::IsEqualityOp(op) {
        *expr = right;
        return true;
    }
    false
}

impl CompareOperation {
    pub unsafe fn IsLiteralCompareUndefined(this: *mut Self, expr: *mut *mut Expression) -> bool {
        MatchLiteralCompareUndefined((*this).left_, Self::op(this), (*this).right_, expr)
            || MatchLiteralCompareUndefined((*this).right_, Self::op(this), (*this).left_, expr)
    }
}

// Check for the pattern: null equals <expression>
pub unsafe fn MatchLiteralCompareNull(
    left: *mut Expression,
    op: Token_Value,
    right: *mut Expression,
    expr: *mut *mut Expression,
) -> bool {
    if Expression::IsNullLiteral(left) && Token::IsEqualityOp(op) {
        *expr = right;
        return true;
    }
    false
}

impl CompareOperation {
    pub unsafe fn IsLiteralCompareNull(this: *mut Self, expr: *mut *mut Expression) -> bool {
        MatchLiteralCompareNull((*this).left_, Self::op(this), (*this).right_, expr)
            || MatchLiteralCompareNull((*this).right_, Self::op(this), (*this).left_, expr)
    }
}

pub unsafe fn MatchLiteralCompareEqualVariable(
    left: *mut Expression,
    op: Token_Value,
    right: *mut Expression,
    expr: *mut *mut Expression,
    literal: *mut *mut Literal,
) -> bool {
    if Token::IsEqualityOp(op)
        && !AstNode::AsVariableProxy(left as *mut AstNode).is_null()
        && Expression::IsStringLiteral(right)
    {
        *expr = AstNode::AsVariableProxy(left as *mut AstNode) as *mut Expression;
        *literal = AstNode::AsLiteral(right as *mut AstNode);
        return true;
    }
    false
}

impl CompareOperation {
    pub unsafe fn IsLiteralCompareEqualVariable(
        this: *mut Self,
        expr: *mut *mut Expression,
        literal: *mut *mut Literal,
    ) -> bool {
        MatchLiteralCompareEqualVariable((*this).left_, Self::op(this), (*this).right_, expr, literal)
            || MatchLiteralCompareEqualVariable((*this).right_, Self::op(this), (*this).left_, expr, literal)
    }
}

impl CallBase {
    pub unsafe fn ComputeSpreadPosition(this: *mut Self) {
        let arguments_length = ZoneList_Expression_ptr::length(&raw const (*this).arguments_);
        let mut first_spread_index: i32 = 0;
        while first_spread_index < arguments_length {
            if (**ZoneList_Expression_ptr::at(&raw const (*this).arguments_, first_spread_index)).base.IsSpread() {
                break;
            }
            first_spread_index = first_spread_index.wrapping_add(1);
        }
        let mut position: CallBase_SpreadPosition = 0;
        if first_spread_index == arguments_length.wrapping_sub(1) {
            position = Self::kHasFinalSpread;
        } else {
            position = Self::kHasNonFinalSpread;
        }
        (*this).base.base.bit_field_ |= BitField_SpreadPosition_7_2::encode(position);
    }
}

impl Call {
    pub unsafe fn GetCallType(this: *const Self) -> Call_CallType {
        let proxy = AstNode::AsVariableProxy(CallBase::expression(this as *const CallBase) as *mut AstNode);
        if !proxy.is_null() {
            if Variable::IsUnallocated(VariableProxy::var(proxy)) {
                return Self::GLOBAL_CALL;
            } else if Variable::IsLookupSlot(VariableProxy::var(proxy)) {
                // Calls going through 'with' always use VariableMode::kDynamic rather
                // than VariableMode::kDynamicLocal or VariableMode::kDynamicGlobal.
                return if Variable::mode(VariableProxy::var(proxy)) == variable_mode::kDynamic {
                    Self::WITH_CALL
                } else {
                    Self::OTHER_CALL
                };
            }
        }
        if (*CallBase::expression(this as *const CallBase)).base.IsSuperCallReference() {
            return Self::SUPER_CALL;
        }
        let mut property = AstNode::AsProperty(CallBase::expression(this as *const CallBase) as *mut AstNode);
        let mut is_optional_chain: bool = false;
        if property.is_null() && (*CallBase::expression(this as *const CallBase)).base.IsOptionalChain() {
            is_optional_chain = true;
            property = AstNode::AsProperty(
                (*AstNode::AsOptionalChain(CallBase::expression(this as *const CallBase) as *mut AstNode)).expression()
                    as *mut AstNode,
            );
        }
        if !property.is_null() {
            if Property::IsPrivateReference(property) {
                if is_optional_chain {
                    return Self::PRIVATE_OPTIONAL_CHAIN_CALL;
                }
                return Self::PRIVATE_CALL;
            }
            let is_super = Property::IsSuperAccess(property);
            if Expression::IsPropertyName(Property::key(property)) {
                if is_super {
                    return Self::NAMED_SUPER_PROPERTY_CALL;
                }
                if is_optional_chain {
                    return Self::NAMED_OPTIONAL_CHAIN_PROPERTY_CALL;
                }
                return Self::NAMED_PROPERTY_CALL;
            } else {
                if is_super {
                    return Self::KEYED_SUPER_PROPERTY_CALL;
                }
                if is_optional_chain {
                    return Self::KEYED_OPTIONAL_CHAIN_PROPERTY_CALL;
                }
                return Self::KEYED_PROPERTY_CALL;
            }
        }
        Self::OTHER_CALL
    }
}

impl CaseClause {
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        label: *mut Expression,
        statements: *const ScopedList_Statement_ptr_void_ptr,
    ) {
        (*this).label_ = label;
        (*this).statements_ = ZoneList_Statement_ptr::new_Vector_const_Statement_ptr(
            ScopedList_Statement_ptr_void_ptr::ToConstVector(statements),
            zone,
        );
    }
}

impl Literal {
    pub unsafe fn IsPropertyName(this: *const Self) -> bool {
        if (*this).type_() as i32 != Self::kString as i32 {
            return false;
        }
        let mut index: u32 = 0;
        !AstRawString::AsArrayIndex((*this).string_, &raw mut index)
    }

    pub unsafe fn ToUint32(this: *const Self, value: *mut u32) -> bool {
        match (*this).type_() {
            Self::kString => AstRawString::AsArrayIndex((*this).string_, value),
            Self::kSmi => {
                if *(*this).smi_() < 0 {
                    return false;
                }
                *value = *(*this).smi_() as u32;
                true
            }
            Self::kHeapNumber => DoubleToUint32IfEqualToSelf((*this).AsNumber(), value),
            _ => false,
        }
    }

    pub unsafe fn AsArrayIndex(this: *const Self, value: *mut u32) -> bool {
        Self::ToUint32(this, value) && *value != kMaxUInt32
    }

    pub unsafe fn BuildValue_Isolate(this: *const Self, isolate: *mut Isolate) -> DirectHandle_Object {
        match (*this).type_() {
            Self::kSmi => {
                return DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                    Smi::FromInt(*(*this).smi_()),
                    isolate,
                ));
            }
            Self::kHeapNumber => {
                return DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_1(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    *(*this).number_(),
                ));
            }
            Self::kString => return DirectHandle_Object::new_InternalizedString(AstRawString::string((*this).string_)),
            Self::kConsString => {
                return DirectHandle_Object::new_String_(AstConsString::AllocateFlat_Isolate(
                    *(*this).cons_string_(),
                    isolate,
                ));
            }
            Self::kBoolean => {
                return DirectHandle_Object::new_Boolean(FactoryBase_Factory::ToBoolean(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    *(*this).boolean_(),
                ));
            }
            Self::kNull => {
                return DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                ));
            }
            Self::kUndefined => {
                return DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            Self::kTheHole => {
                return DirectHandle_Object::new_TheHole(FactoryBase_Factory::the_hole_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                ));
            }
            Self::kBigInt => {
                // This should never fail: the parser will never create a BigInt
                // literal that cannot be allocated.
                return DirectHandle_Object::new_BigInt(
                    BigIntLiteral_Isolate(isolate, (*(*this).bigint_()).c_str()).ToHandleChecked(),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn BuildValue_LocalIsolate(this: *const Self, isolate: *mut LocalIsolate) -> DirectHandle_Object {
        match (*this).type_() {
            Self::kSmi => {
                return DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi_LocalIsolate_ptr(
                    Smi::FromInt(*(*this).smi_()),
                    isolate,
                ));
            }
            Self::kHeapNumber => {
                return DirectHandle_Object::new_Number(FactoryBase_LocalFactory::NewNumber_1(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                    *(*this).number_(),
                ));
            }
            Self::kString => return DirectHandle_Object::new_InternalizedString(AstRawString::string((*this).string_)),
            Self::kConsString => {
                return DirectHandle_Object::new_String_(AstConsString::AllocateFlat_LocalIsolate(
                    *(*this).cons_string_(),
                    isolate,
                ));
            }
            Self::kBoolean => {
                return DirectHandle_Object::new_Boolean(FactoryBase_LocalFactory::ToBoolean(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                    *(*this).boolean_(),
                ));
            }
            Self::kNull => {
                return DirectHandle_Object::new_Null(FactoryBase_LocalFactory::null_value(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                ));
            }
            Self::kUndefined => {
                return DirectHandle_Object::new_Undefined(FactoryBase_LocalFactory::undefined_value(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                ));
            }
            Self::kTheHole => {
                return DirectHandle_Object::new_TheHole(FactoryBase_LocalFactory::the_hole_value(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                ));
            }
            Self::kBigInt => {
                // This should never fail: the parser will never create a BigInt
                // literal that cannot be allocated.
                return DirectHandle_Object::new_BigInt(
                    BigIntLiteral_LocalIsolate(isolate, (*(*this).bigint_()).c_str()).ToHandleChecked(),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ToBooleanIsTrue(this: *const Self) -> bool {
        match (*this).type_() {
            Self::kSmi => return *(*this).smi_() != 0,
            Self::kHeapNumber => return DoubleToBoolean(*(*this).number_()),
            Self::kString => return !AstRawString::IsEmpty((*this).string_),
            Self::kConsString => return !AstConsString::IsEmpty(*(*this).cons_string_()),
            Self::kNull | Self::kUndefined => return false,
            Self::kBoolean => return *(*this).boolean_(),
            Self::kBigInt => {
                let bigint_str: *const i8 = (*(*this).bigint_()).c_str();
                let length: usize = rt::strlen(bigint_str);
                if length == 1 && *bigint_str.add(0) as u8 == b'0' {
                    return false;
                }
                // Skip over any radix prefix; BigInts with length > 1 only
                // begin with zero if they include a radix.
                for i in if *bigint_str.add(0) as u8 == b'0' { 2i32 } else { 0i32 } as usize..length {
                    if *bigint_str.add(i) as u8 != b'0' {
                        return true;
                    }
                }
                return false;
            }
            Self::kTheHole => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Hash(this: *mut Self) -> u32 {
        let mut index: u32 = 0;
        if Self::AsArrayIndex(this, &raw mut index) {
            // Treat array indices as numbers, so that array indices are de-duped
            // correctly even if one of them is a string and the other is a number.
            return hash64(index as usize) as u32;
        }
        if (*this).IsRawString() {
            AstRawString::Hash(Self::AsRawString(this))
        } else {
            hash64(double_to_uint64((*this).AsNumber())) as u32
        }
    }

    // static
    pub unsafe fn Match(a: *mut rt::c_void, b: *mut rt::c_void) -> bool {
        let x = a as *mut Self;
        let y = b as *mut Self;
        let mut index_x: u32 = 0;
        let mut index_y: u32 = 0;
        if Self::AsArrayIndex(x, &raw mut index_x) {
            return Self::AsArrayIndex(y, &raw mut index_y) && index_x == index_y;
        }
        ((*x).IsRawString() && (*y).IsRawString() && Self::AsRawString(x) == Self::AsRawString(y))
            || ((*x).IsNumber() && (*y).IsNumber() && (*x).AsNumber() == (*y).AsNumber())
    }
}

impl AstNodeFactory {
    pub unsafe fn NewNumberLiteral(this: *mut Self, mut number: f64, mut pos: i32) -> *mut Literal {
        let mut int_value: i32 = 0;
        if DoubleToSmiInteger(number, &raw mut int_value) {
            return Self::NewSmiLiteral(this, int_value, pos);
        }
        Zone::New_Literal_f64_ref_i32_ref((*this).zone_, &raw mut number, &raw mut pos)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstNode {
    pub position_: i32,
    pub bit_field_: u32,
}

pub type AstNode_NodeType = u8;
impl AstNode {
    pub const kVariableDeclaration: AstNode_NodeType = 0;
    pub const kFunctionDeclaration: AstNode_NodeType = 1;
    pub const kDoWhileStatement: AstNode_NodeType = 2;
    pub const kWhileStatement: AstNode_NodeType = 3;
    pub const kForStatement: AstNode_NodeType = 4;
    pub const kForInStatement: AstNode_NodeType = 5;
    pub const kForOfStatement: AstNode_NodeType = 6;
    pub const kBlock: AstNode_NodeType = 7;
    pub const kSwitchStatement: AstNode_NodeType = 8;
    pub const kExpressionStatement: AstNode_NodeType = 9;
    pub const kEmptyStatement: AstNode_NodeType = 10;
    pub const kSloppyBlockFunctionStatement: AstNode_NodeType = 11;
    pub const kIfStatement: AstNode_NodeType = 12;
    pub const kContinueStatement: AstNode_NodeType = 13;
    pub const kBreakStatement: AstNode_NodeType = 14;
    pub const kReturnStatement: AstNode_NodeType = 15;
    pub const kWithStatement: AstNode_NodeType = 16;
    pub const kTryCatchStatement: AstNode_NodeType = 17;
    pub const kTryFinallyStatement: AstNode_NodeType = 18;
    pub const kDebuggerStatement: AstNode_NodeType = 19;
    pub const kInitializeClassMembersStatement: AstNode_NodeType = 20;
    pub const kInitializeClassStaticElementsStatement: AstNode_NodeType = 21;
    pub const kAutoAccessorGetterBody: AstNode_NodeType = 22;
    pub const kAutoAccessorSetterBody: AstNode_NodeType = 23;
    pub const kRegExpLiteral: AstNode_NodeType = 24;
    pub const kObjectLiteral: AstNode_NodeType = 25;
    pub const kArrayLiteral: AstNode_NodeType = 26;
    pub const kAssignment: AstNode_NodeType = 27;
    pub const kAwait: AstNode_NodeType = 28;
    pub const kBinaryOperation: AstNode_NodeType = 29;
    pub const kNaryOperation: AstNode_NodeType = 30;
    pub const kCall: AstNode_NodeType = 31;
    pub const kSuperCallForwardArgs: AstNode_NodeType = 32;
    pub const kCallNew: AstNode_NodeType = 33;
    pub const kCallRuntime: AstNode_NodeType = 34;
    pub const kClassLiteral: AstNode_NodeType = 35;
    pub const kCompareOperation: AstNode_NodeType = 36;
    pub const kCompoundAssignment: AstNode_NodeType = 37;
    pub const kConditionalChain: AstNode_NodeType = 38;
    pub const kConditional: AstNode_NodeType = 39;
    pub const kCountOperation: AstNode_NodeType = 40;
    pub const kEmptyParentheses: AstNode_NodeType = 41;
    pub const kFunctionLiteral: AstNode_NodeType = 42;
    pub const kGetTemplateObject: AstNode_NodeType = 43;
    pub const kImportCallExpression: AstNode_NodeType = 44;
    pub const kLiteral: AstNode_NodeType = 45;
    pub const kNativeFunctionLiteral: AstNode_NodeType = 46;
    pub const kOptionalChain: AstNode_NodeType = 47;
    pub const kProperty: AstNode_NodeType = 48;
    pub const kSpread: AstNode_NodeType = 49;
    pub const kSuperCallReference: AstNode_NodeType = 50;
    pub const kSuperPropertyReference: AstNode_NodeType = 51;
    pub const kTemplateLiteral: AstNode_NodeType = 52;
    pub const kThisExpression: AstNode_NodeType = 53;
    pub const kThrow: AstNode_NodeType = 54;
    pub const kUnaryOperation: AstNode_NodeType = 55;
    pub const kVariableProxy: AstNode_NodeType = 56;
    pub const kYield: AstNode_NodeType = 57;
    pub const kYieldStar: AstNode_NodeType = 58;
    pub const kFailureExpression: AstNode_NodeType = 59;

    #[inline]
    pub unsafe fn node_type(self) -> AstNode_NodeType { BitField_NodeType_0_6::decode(self.bit_field_) }

    #[inline]
    pub unsafe fn position(self) -> i32 { self.position_ }

    #[inline]
    pub unsafe fn new(position: i32, type_: AstNode_NodeType) -> Self {
        Self { position_: position, bit_field_: BitField_NodeType_0_6::encode(type_) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Statement {
    pub base: AstNode,
}

impl Statement {
    #[inline]
    pub unsafe fn new(position: i32, type_: AstNode_NodeType) -> Self { Self { base: AstNode::new(position, type_) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Expression {
    pub base: AstNode,
}

impl Expression {
    // True if either null literal or undefined literal.
    #[inline]
    pub unsafe fn IsNullOrUndefinedLiteral(this: *const Self) -> bool {
        Self::IsNullLiteral(this) || Self::IsUndefinedLiteral(this)
    }

    #[inline]
    pub unsafe fn IsPattern(this: *mut Self) -> bool {
        IsInRange_NodeType_NodeType((*this).base.node_type(), AstNode::kObjectLiteral, AstNode::kArrayLiteral)
    }

    #[inline]
    pub unsafe fn is_parenthesized(self) -> bool { BitField_bool_6_1::decode(self.base.bit_field_) }

    #[inline]
    pub unsafe fn mark_parenthesized(this: *mut Self) {
        (*this).base.bit_field_ = BitField_bool_6_1::update((*this).base.bit_field_, true);
    }

    #[inline]
    pub unsafe fn clear_parenthesized(this: *mut Self) {
        (*this).base.bit_field_ = BitField_bool_6_1::update((*this).base.bit_field_, false);
    }

    #[inline]
    pub unsafe fn new(pos: i32, type_: AstNode_NodeType) -> Self { Self { base: AstNode::new(pos, type_) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailureExpression {
    pub base: Expression,
}

impl FailureExpression {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Expression::new(kNoSourcePosition, AstNode::kFailureExpression) } }
}

// V8's notion of BreakableStatement does not correspond to the notion of
// BreakableStatement in ECMAScript. In V8, the idea is that a
// BreakableStatement is a statement that can be the target of a break
// statement.
//
// Since we don't want to track a list of labels for all kinds of statements, we
// only declare switches, loops, and blocks as BreakableStatements.  This means
// that we implement breaks targeting other statement forms as breaks targeting
// a substatement thereof. For instance, in "foo: if (b) { f(); break foo; }" we
// pretend that foo is the label of the inner block. That's okay because one
// can't observe the difference.
// TODO(verwaest): Reconsider this optimization now that the tracking of labels
// is done at runtime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakableStatement {
    pub base: Statement,
}

impl BreakableStatement {
    #[inline]
    pub unsafe fn new(position: i32, type_: AstNode_NodeType) -> Self { Self { base: Statement::new(position, type_) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Block {
    pub base: BreakableStatement,
    pub statements_: ZoneList_Statement_ptr,
    pub scope_: *mut Scope,
}

impl Block {
    #[inline]
    pub unsafe fn statements(this: *mut Self) -> *mut ZoneList_Statement_ptr { &raw mut (*this).statements_ }

    #[inline]
    pub unsafe fn ignore_completion_value(this: *const Self) -> bool {
        BitField_bool_6_1::decode((*this).base.base.base.bit_field_)
    }

    #[inline]
    pub unsafe fn is_breakable(this: *const Self) -> bool {
        BitField_bool_7_1::decode((*this).base.base.base.bit_field_)
    }

    #[inline]
    pub unsafe fn is_initialization_block_for_parameters(this: *const Self) -> bool {
        BitField_bool_8_1::decode((*this).base.base.base.bit_field_)
    }

    #[inline]
    pub unsafe fn scope(this: *const Self) -> *mut Scope { (*this).scope_ }

    #[inline]
    pub unsafe fn set_scope(this: *mut Self, scope: *mut Scope) { (*this).scope_ = scope; }

    #[inline]
    pub unsafe fn InitializeStatements(
        this: *mut Self,
        statements: *const ScopedList_Statement_ptr_void_ptr,
        zone: *mut Zone,
    ) {
        ZoneList_Statement_ptr::op_assign(
            &raw mut (*this).statements_,
            &mut ZoneList_Statement_ptr::new_Vector_const_Statement_ptr(
                ScopedList_Statement_ptr_void_ptr::ToConstVector(statements),
                zone,
            ),
        );
    }

    #[inline]
    pub unsafe fn new_Zone_ptr(
        zone: *mut Zone,
        capacity: i32,
        ignore_completion_value: bool,
        is_breakable: bool,
        is_initialization_block_for_parameters: bool,
    ) -> Self {
        let mut this = Self {
            base: BreakableStatement::new(kNoSourcePosition, AstNode::kBlock),
            statements_: ZoneList_Statement_ptr::new(capacity, zone),
            scope_: std::ptr::null_mut::<Scope>(),
        };
        this.base.base.base.bit_field_ |= BitField_bool_6_1::encode(ignore_completion_value)
            | BitField_bool_7_1::encode(is_breakable)
            | BitField_bool_8_1::encode(is_initialization_block_for_parameters);
        this
    }

    #[inline]
    pub unsafe fn new(
        ignore_completion_value: bool,
        is_breakable: bool,
        is_initialization_block_for_parameters: bool,
    ) -> Self {
        Self::new_Zone_ptr(
            std::ptr::null_mut::<Zone>(),
            0,
            ignore_completion_value,
            is_breakable,
            is_initialization_block_for_parameters,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Declaration {
    pub base: AstNode,
    pub var_: *mut Variable,
    pub next_: *mut Declaration,
}

impl Declaration {
    #[inline]
    pub unsafe fn var(this: *const Self) -> *mut Variable { (*this).var_ }

    #[inline]
    pub unsafe fn set_var(this: *mut Self, var: *mut Variable) { (*this).var_ = var; }

    #[inline]
    pub unsafe fn new(pos: i32, type_: AstNode_NodeType) -> Self {
        Self {
            base: AstNode::new(pos, type_),
            var_: std::ptr::null_mut::<Variable>(),
            next_: std::ptr::null_mut::<Self>(),
        }
    }

    // Declarations list threaded through the declarations.
    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableDeclaration {
    pub base: Declaration,
}

impl VariableDeclaration {
    #[inline]
    pub unsafe fn new(pos: i32, is_nested: bool) -> Self {
        let mut this = Self { base: Declaration::new(pos, AstNode::kVariableDeclaration) };
        this.base.base.bit_field_ = BitField_bool_6_1::update(this.base.base.bit_field_, is_nested);
        this
    }
}

// For var declarations that appear in a block scope.
// Only distinguished from VariableDeclaration during Scope analysis,
// so it doesn't get its own NodeType.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NestedVariableDeclaration {
    pub base: VariableDeclaration,
    // Nested scope from which the declaration originated.
    pub scope_: *mut Scope,
}

impl NestedVariableDeclaration {
    #[inline]
    pub unsafe fn scope(this: *const Self) -> *mut Scope { (*this).scope_ }

    #[inline]
    pub unsafe fn new(scope: *mut Scope, pos: i32) -> Self {
        Self { base: VariableDeclaration::new(pos, true), scope_: scope }
    }
}

impl VariableDeclaration {
    #[inline]
    pub unsafe fn AsNested(this: *mut Self) -> *mut NestedVariableDeclaration {
        if BitField_bool_6_1::decode((*this).base.base.bit_field_) {
            this as *mut NestedVariableDeclaration
        } else {
            std::ptr::null_mut::<NestedVariableDeclaration>()
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionDeclaration {
    pub base: Declaration,
    pub fun_: *mut FunctionLiteral,
}

impl FunctionDeclaration {
    #[inline]
    pub unsafe fn fun(this: *const Self) -> *mut FunctionLiteral { (*this).fun_ }

    #[inline]
    pub unsafe fn new(fun: *mut FunctionLiteral, pos: i32) -> Self {
        Self { base: Declaration::new(pos, AstNode::kFunctionDeclaration), fun_: fun }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterationStatement {
    pub base: BreakableStatement,
    pub body_: *mut Statement,
}

impl IterationStatement {
    #[inline]
    pub unsafe fn body(self) -> *mut Statement { self.body_ }

    #[inline]
    pub unsafe fn set_body(this: *mut Self, s: *mut Statement) { (*this).body_ = s; }

    #[inline]
    pub unsafe fn new(pos: i32, type_: AstNode_NodeType) -> Self {
        Self { base: BreakableStatement::new(pos, type_), body_: std::ptr::null_mut::<Statement>() }
    }

    #[inline]
    pub unsafe fn Initialize(this: *mut Self, body: *mut Statement) { (*this).body_ = body; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoWhileStatement {
    pub base: IterationStatement,
    pub cond_: *mut Expression,
}

impl DoWhileStatement {
    #[inline]
    pub unsafe fn Initialize(this: *mut Self, cond: *mut Expression, body: *mut Statement) {
        IterationStatement::Initialize(this as *mut IterationStatement, body);
        (*this).cond_ = cond;
    }

    #[inline]
    pub unsafe fn cond(this: *const Self) -> *mut Expression { (*this).cond_ }

    #[inline]
    pub unsafe fn new(pos: i32) -> Self {
        Self {
            base: IterationStatement::new(pos, AstNode::kDoWhileStatement),
            cond_: std::ptr::null_mut::<Expression>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WhileStatement {
    pub base: IterationStatement,
    pub cond_: *mut Expression,
}

impl WhileStatement {
    #[inline]
    pub unsafe fn Initialize(this: *mut Self, cond: *mut Expression, body: *mut Statement) {
        IterationStatement::Initialize(this as *mut IterationStatement, body);
        (*this).cond_ = cond;
    }

    #[inline]
    pub unsafe fn cond(this: *const Self) -> *mut Expression { (*this).cond_ }

    #[inline]
    pub unsafe fn new(pos: i32) -> Self {
        Self { base: IterationStatement::new(pos, AstNode::kWhileStatement), cond_: std::ptr::null_mut::<Expression>() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForStatement {
    pub base: IterationStatement,
    pub init_: *mut Statement,
    pub cond_: *mut Expression,
    pub next_: *mut Statement,
}

impl ForStatement {
    #[inline]
    pub unsafe fn Initialize(
        this: *mut Self,
        init: *mut Statement,
        cond: *mut Expression,
        next: *mut Statement,
        body: *mut Statement,
    ) {
        IterationStatement::Initialize(this as *mut IterationStatement, body);
        (*this).init_ = init;
        (*this).cond_ = cond;
        (*this).next_ = next;
    }

    #[inline]
    pub unsafe fn init(this: *const Self) -> *mut Statement { (*this).init_ }

    #[inline]
    pub unsafe fn cond(this: *const Self) -> *mut Expression { (*this).cond_ }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Statement { (*this).next_ }

    #[inline]
    pub unsafe fn new(pos: i32) -> Self {
        Self {
            base: IterationStatement::new(pos, AstNode::kForStatement),
            init_: std::ptr::null_mut::<Statement>(),
            cond_: std::ptr::null_mut::<Expression>(),
            next_: std::ptr::null_mut::<Statement>(),
        }
    }
}

// Shared class for for-in and for-of statements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachStatement {
    pub base: IterationStatement,
    pub each_: *mut Expression,
    pub subject_: *mut Expression,
    pub subject_scope_: *mut Scope,
}

pub type ForEachStatement_VisitMode = u32;
impl ForEachStatement {
    pub const ENUMERATE: ForEachStatement_VisitMode = 0;
    pub const ITERATE: ForEachStatement_VisitMode = 1;

    #[inline]
    pub unsafe fn VisitModeString(mode: ForEachStatement_VisitMode) -> *const i8 {
        (if mode as i32 == Self::ITERATE as i32 {
            c"for-of".as_ptr() as *const [i8; 7]
        } else {
            c"for-in".as_ptr() as *const [i8; 7]
        }) as *const i8
    }

    #[inline]
    pub unsafe fn Initialize(
        this: *mut Self,
        each: *mut Expression,
        subject: *mut Expression,
        body: *mut Statement,
        subject_scope: *mut Scope,
    ) {
        IterationStatement::Initialize(this as *mut IterationStatement, body);
        (*this).each_ = each;
        (*this).subject_ = subject;
        (*this).subject_scope_ = subject_scope;
    }

    #[inline]
    pub unsafe fn each(this: *const Self) -> *mut Expression { (*this).each_ }

    #[inline]
    pub unsafe fn subject(this: *const Self) -> *mut Expression { (*this).subject_ }

    // The parser wraps the `subject` expression into a hidden block scope
    // in some cases. Otherwise the debugger gets confused when pausing in the
    // `subject` expression.
    #[inline]
    pub unsafe fn subject_scope(this: *const Self) -> *mut Scope { (*this).subject_scope_ }

    #[inline]
    pub unsafe fn new(pos: i32, type_: AstNode_NodeType) -> Self {
        Self {
            base: IterationStatement::new(pos, type_),
            each_: std::ptr::null_mut::<Expression>(),
            subject_: std::ptr::null_mut::<Expression>(),
            subject_scope_: std::ptr::null_mut::<Scope>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInStatement {
    pub base: ForEachStatement,
}

impl ForInStatement {
    #[inline]
    pub unsafe fn new(pos: i32) -> Self { Self { base: ForEachStatement::new(pos, AstNode::kForInStatement) } }
}

pub type IteratorType = i32;
pub mod iterator_type {
    pub const kNormal: i32 = 0;
    pub const kAsync: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfStatement {
    pub base: ForEachStatement,
    pub type_: IteratorType,
}

impl ForOfStatement {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> IteratorType { (*this).type_ }

    #[inline]
    pub unsafe fn new(pos: i32, type_: IteratorType) -> Self {
        Self { base: ForEachStatement::new(pos, AstNode::kForOfStatement), type_ }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionStatement {
    pub base: Statement,
    pub expression_: *mut Expression,
}

impl ExpressionStatement {
    #[inline]
    pub unsafe fn set_expression(this: *mut Self, e: *mut Expression) { (*this).expression_ = e; }

    #[inline]
    pub unsafe fn expression(self) -> *mut Expression { self.expression_ }

    #[inline]
    pub unsafe fn new(expression: *mut Expression, pos: i32) -> Self {
        Self { base: Statement::new(pos, AstNode::kExpressionStatement), expression_: expression }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpStatement {
    pub base: Statement,
}

impl JumpStatement {
    #[inline]
    pub unsafe fn new(pos: i32, type_: AstNode_NodeType) -> Self { Self { base: Statement::new(pos, type_) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinueStatement {
    pub base: JumpStatement,
    pub target_: *mut IterationStatement,
}

impl ContinueStatement {
    #[inline]
    pub unsafe fn target(self) -> *mut IterationStatement { self.target_ }

    #[inline]
    pub unsafe fn new(target: *mut IterationStatement, pos: i32) -> Self {
        Self { base: JumpStatement::new(pos, AstNode::kContinueStatement), target_: target }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakStatement {
    pub base: JumpStatement,
    pub target_: *mut BreakableStatement,
}

impl BreakStatement {
    #[inline]
    pub unsafe fn target(self) -> *mut BreakableStatement { self.target_ }

    #[inline]
    pub unsafe fn new(target: *mut BreakableStatement, pos: i32) -> Self {
        Self { base: JumpStatement::new(pos, AstNode::kBreakStatement), target_: target }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnStatement {
    pub base: JumpStatement,
    pub expression_: *mut Expression,
    pub end_position_: i32,
}

pub type ReturnStatement_Type = u32;
impl ReturnStatement {
    pub const kNormal: ReturnStatement_Type = 0;
    pub const kAsyncReturn: ReturnStatement_Type = 1;
    pub const kSyntheticAsyncReturn: ReturnStatement_Type = 2;

    #[inline]
    pub unsafe fn expression(this: *const Self) -> *mut Expression { (*this).expression_ }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> ReturnStatement_Type {
        BitField_Type_6_2::decode((*this).base.base.base.bit_field_)
    }

    #[inline]
    pub unsafe fn is_async_return(this: *const Self) -> bool { Self::type_(this) as i32 != Self::kNormal as i32 }

    #[inline]
    pub unsafe fn is_synthetic_async_return(this: *const Self) -> bool {
        Self::type_(this) as i32 == Self::kSyntheticAsyncReturn as i32
    }

    // This constant is used to indicate that the return position
    // from the FunctionLiteral should be used when emitting code.
    pub const kFunctionLiteralReturnPosition: i32 = -2;

    #[inline]
    pub unsafe fn end_position(this: *const Self) -> i32 { (*this).end_position_ }

    #[inline]
    pub unsafe fn new(expression: *mut Expression, type_: ReturnStatement_Type, pos: i32, end_position: i32) -> Self {
        let mut this = Self {
            base: JumpStatement::new(pos, AstNode::kReturnStatement),
            expression_: expression,
            end_position_: end_position,
        };
        this.base.base.base.bit_field_ |= BitField_Type_6_2::encode(type_);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithStatement {
    pub base: Statement,
    pub scope_: *mut Scope,
    pub expression_: *mut Expression,
    pub statement_: *mut Statement,
}

impl WithStatement {
    #[inline]
    pub unsafe fn scope(this: *mut Self) -> *mut Scope { (*this).scope_ }

    #[inline]
    pub unsafe fn expression(this: *const Self) -> *mut Expression { (*this).expression_ }

    #[inline]
    pub unsafe fn statement(this: *const Self) -> *mut Statement { (*this).statement_ }

    #[inline]
    pub unsafe fn set_statement(this: *mut Self, s: *mut Statement) { (*this).statement_ = s; }

    #[inline]
    pub unsafe fn new(scope: *mut Scope, expression: *mut Expression, statement: *mut Statement, pos: i32) -> Self {
        Self {
            base: Statement::new(pos, AstNode::kWithStatement),
            scope_: scope,
            expression_: expression,
            statement_: statement,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaseClause {
    pub label_: *mut Expression,
    pub statements_: ZoneList_Statement_ptr,
}

impl CaseClause {
    #[inline]
    pub unsafe fn is_default(this: *const Self) -> bool { (*this).label_.is_null() }

    #[inline]
    pub unsafe fn label(this: *const Self) -> *mut Expression { (*this).label_ }

    #[inline]
    pub unsafe fn statements(this: *mut Self) -> *mut ZoneList_Statement_ptr { &raw mut (*this).statements_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchStatement {
    pub base: BreakableStatement,
    pub tag_: *mut Expression,
    pub cases_: ZoneList_CaseClause_ptr,
}

impl SwitchStatement {
    #[inline]
    pub unsafe fn tag(this: *const Self) -> *mut Expression { (*this).tag_ }

    #[inline]
    pub unsafe fn set_tag(this: *mut Self, t: *mut Expression) { (*this).tag_ = t; }

    #[inline]
    pub unsafe fn cases(this: *mut Self) -> *mut ZoneList_CaseClause_ptr { &raw mut (*this).cases_ }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, tag: *mut Expression, pos: i32) -> Self {
        Self {
            base: BreakableStatement::new(pos, AstNode::kSwitchStatement),
            tag_: tag,
            cases_: ZoneList_CaseClause_ptr::new(4, zone),
        }
    }
}

// If-statements always have non-null references to their then- and
// else-parts. When parsing if-statements with no explicit else-part,
// the parser implicitly creates an empty statement. Use the
// HasThenStatement() and HasElseStatement() functions to check if a
// given if-statement has a then- or an else-part containing code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfStatement {
    pub base: Statement,
    pub condition_: *mut Expression,
    pub then_statement_: *mut Statement,
    pub else_statement_: *mut Statement,
}

impl IfStatement {
    #[inline]
    pub unsafe fn HasElseStatement(this: *const Self) -> bool { !(*(*this).else_statement_).base.IsEmptyStatement() }

    #[inline]
    pub unsafe fn condition(this: *const Self) -> *mut Expression { (*this).condition_ }

    #[inline]
    pub unsafe fn then_statement(this: *const Self) -> *mut Statement { (*this).then_statement_ }

    #[inline]
    pub unsafe fn else_statement(this: *const Self) -> *mut Statement { (*this).else_statement_ }

    #[inline]
    pub unsafe fn set_then_statement(this: *mut Self, s: *mut Statement) { (*this).then_statement_ = s; }

    #[inline]
    pub unsafe fn set_else_statement(this: *mut Self, s: *mut Statement) { (*this).else_statement_ = s; }

    #[inline]
    pub unsafe fn new(
        condition: *mut Expression,
        then_statement: *mut Statement,
        else_statement: *mut Statement,
        pos: i32,
    ) -> Self {
        Self {
            base: Statement::new(pos, AstNode::kIfStatement),
            condition_: condition,
            then_statement_: then_statement,
            else_statement_: else_statement,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryStatement {
    pub base: Statement,
    pub try_block_: *mut Block,
}

impl TryStatement {
    #[inline]
    pub unsafe fn try_block(self) -> *mut Block { self.try_block_ }

    #[inline]
    pub unsafe fn set_try_block(this: *mut Self, b: *mut Block) { (*this).try_block_ = b; }

    #[inline]
    pub unsafe fn new(try_block: *mut Block, pos: i32, type_: AstNode_NodeType) -> Self {
        Self { base: Statement::new(pos, type_), try_block_: try_block }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchStatement {
    pub base: TryStatement,
    pub scope_: *mut Scope,
    pub catch_block_: *mut Block,
    pub catch_prediction_: HandlerTable_CatchPrediction,
}

impl TryCatchStatement {
    #[inline]
    pub unsafe fn scope(this: *mut Self) -> *mut Scope { (*this).scope_ }

    #[inline]
    pub unsafe fn catch_block(this: *const Self) -> *mut Block { (*this).catch_block_ }

    #[inline]
    pub unsafe fn set_catch_block(this: *mut Self, b: *mut Block) { (*this).catch_block_ = b; }

    // Prediction of whether exceptions thrown into the handler for this try block
    // will be caught.
    //
    // BytecodeGenerator tracks the state of catch prediction, which can change
    // with each TryCatchStatement encountered. The tracked catch prediction is
    // later compiled into the code's handler table. The runtime uses this
    // information to implement a feature that notifies the debugger when an
    // uncaught exception is thrown, _before_ the exception propagates to the top.
    //
    // If this try/catch statement is meant to rethrow (HandlerTable::UNCAUGHT),
    // the catch prediction value is set to the same value as the surrounding
    // catch prediction.
    //
    // Since it's generally undecidable whether an exception will be caught, our
    // prediction is only an approximation.
    // ---------------------------------------------------------------------------
    #[inline]
    pub unsafe fn GetCatchPrediction(
        this: *const Self,
        outer_catch_prediction: HandlerTable_CatchPrediction,
    ) -> HandlerTable_CatchPrediction {
        if (*this).catch_prediction_ as i32 == HandlerTable::UNCAUGHT as i32 {
            return outer_catch_prediction;
        }
        (*this).catch_prediction_
    }

    // Indicates whether or not code should be generated to clear the pending
    // exception. The exception is cleared for cases where the exception
    // is not guaranteed to be rethrown, indicated by the value
    // HandlerTable::UNCAUGHT. If both the current and surrounding catch handler's
    // are predicted uncaught, the exception is not cleared.
    //
    // If this handler is not going to simply rethrow the exception, this method
    // indicates that the isolate's exception message should be cleared
    // before executing the catch_block.
    // In the normal use case, this flag is always on because the message object
    // is not needed anymore when entering the catch block and should not be
    // kept alive.
    // The use case where the flag is off is when the catch block is guaranteed
    // to rethrow the caught exception (using %ReThrow), which reuses the
    // pending message instead of generating a new one.
    // (When the catch block doesn't rethrow but is guaranteed to perform an
    // ordinary throw, not clearing the old message is safe but not very
    // useful.)
    //
    // For scripts in repl mode there is exactly one catch block with
    // UNCAUGHT_ASYNC_AWAIT prediction. This catch block needs to preserve
    // the exception so it can be reused later by the inspector.
    #[inline]
    pub unsafe fn ShouldClearException(
        this: *const Self,
        outer_catch_prediction: HandlerTable_CatchPrediction,
    ) -> bool {
        if (*this).catch_prediction_ as i32 == HandlerTable::UNCAUGHT_ASYNC_AWAIT as i32 {
            return false;
        }
        (*this).catch_prediction_ as i32 != HandlerTable::UNCAUGHT as i32
            || outer_catch_prediction as i32 != HandlerTable::UNCAUGHT as i32
    }

    #[inline]
    pub unsafe fn is_try_catch_for_async(this: *mut Self) -> bool {
        (*this).catch_prediction_ as i32 == HandlerTable::ASYNC_AWAIT as i32
    }

    #[inline]
    pub unsafe fn new(
        try_block: *mut Block,
        scope: *mut Scope,
        catch_block: *mut Block,
        catch_prediction: HandlerTable_CatchPrediction,
        pos: i32,
    ) -> Self {
        Self {
            base: TryStatement::new(try_block, pos, AstNode::kTryCatchStatement),
            scope_: scope,
            catch_block_: catch_block,
            catch_prediction_: catch_prediction,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryFinallyStatement {
    pub base: TryStatement,
    pub finally_block_: *mut Block,
}

impl TryFinallyStatement {
    #[inline]
    pub unsafe fn finally_block(this: *const Self) -> *mut Block { (*this).finally_block_ }

    #[inline]
    pub unsafe fn set_finally_block(this: *mut Self, b: *mut Block) { (*this).finally_block_ = b; }

    #[inline]
    pub unsafe fn new(try_block: *mut Block, finally_block: *mut Block, pos: i32) -> Self {
        Self { base: TryStatement::new(try_block, pos, AstNode::kTryFinallyStatement), finally_block_: finally_block }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebuggerStatement {
    pub base: Statement,
}

impl DebuggerStatement {
    #[inline]
    pub unsafe fn new(pos: i32) -> Self { Self { base: Statement::new(pos, AstNode::kDebuggerStatement) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyStatement {
    pub base: Statement,
}

impl EmptyStatement {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Statement::new(kNoSourcePosition, AstNode::kEmptyStatement) } }
}

// Delegates to another statement, which may be overwritten.
// This was introduced to implement ES2015 Annex B3.3 for conditionally making
// sloppy-mode block-scoped functions have a var binding, which is changed
// from one statement to another during parsing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyBlockFunctionStatement {
    pub base: Statement,
    pub var_: *mut Variable,
    pub statement_: *mut Statement,
    pub next_: *mut SloppyBlockFunctionStatement,
}

impl SloppyBlockFunctionStatement {
    #[inline]
    pub unsafe fn statement(this: *const Self) -> *mut Statement { (*this).statement_ }

    #[inline]
    pub unsafe fn set_statement(this: *mut Self, statement: *mut Statement) { (*this).statement_ = statement; }

    #[inline]
    pub unsafe fn scope(this: *const Self) -> *mut Scope { Variable::scope((*this).var_) }

    #[inline]
    pub unsafe fn var(this: *const Self) -> *mut Variable { (*this).var_ }

    #[inline]
    pub unsafe fn init(this: *const Self) -> Token_Value { BitField_Value_6_8::decode((*this).base.base.bit_field_) }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const AstRawString { Variable::raw_name((*this).var_) }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next_ }

    #[inline]
    pub unsafe fn new(pos: i32, var: *mut Variable, init: Token_Value, statement: *mut Statement) -> Self {
        let mut this = Self {
            base: Statement::new(pos, AstNode::kSloppyBlockFunctionStatement),
            var_: var,
            statement_: statement,
            next_: std::ptr::null_mut::<Self>(),
        };
        this.base.base.bit_field_ = BitField_Value_6_8::update(this.base.base.bit_field_, init);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Literal {
    pub base: Expression,
    pub string_: *const AstRawString,
}

impl Literal {
    #[inline(always)]
    pub unsafe fn cons_string_(&self) -> *mut *mut AstConsString {
        (&raw const *self as *mut u8).add(8) as *mut *mut AstConsString
    }

    #[inline(always)]
    pub unsafe fn smi_(&self) -> *mut i32 { (&raw const *self as *mut u8).add(8) as *mut i32 }

    #[inline(always)]
    pub unsafe fn number_(&self) -> *mut f64 { (&raw const *self as *mut u8).add(8) as *mut f64 }

    #[inline(always)]
    pub unsafe fn bigint_(&self) -> *mut AstBigInt { (&raw const *self as *mut u8).add(8) as *mut AstBigInt }

    #[inline(always)]
    pub unsafe fn boolean_(&self) -> *mut bool { (&raw const *self as *mut u8).add(8) as *mut bool }
}

pub type Literal_Type = u32;
impl Literal {
    pub const kSmi: Literal_Type = 0;
    pub const kHeapNumber: Literal_Type = 1;
    pub const kBigInt: Literal_Type = 2;
    pub const kString: Literal_Type = 3;
    pub const kConsString: Literal_Type = 4;
    pub const kBoolean: Literal_Type = 5;
    pub const kUndefined: Literal_Type = 6;
    pub const kNull: Literal_Type = 7;
    pub const kTheHole: Literal_Type = 8;

    #[inline]
    pub unsafe fn type_(self) -> Literal_Type { BitField_Type_7_4::decode(self.base.base.bit_field_) }

    #[inline]
    pub unsafe fn AsRawPropertyName(this: *mut Self) -> *const AstRawString { (*this).string_ }

    #[inline]
    pub unsafe fn AsSmiLiteral(mut self) -> Tagged_Smi { Smi::FromInt(*self.smi_()) }

    #[inline]
    pub unsafe fn AsBooleanLiteral(mut self) -> bool { *self.boolean_() }

    // Returns true if literal represents a Number.
    #[inline]
    pub unsafe fn IsNumber(self) -> bool {
        self.type_() as i32 == Self::kHeapNumber as i32 || self.type_() as i32 == Self::kSmi as i32
    }

    #[inline]
    pub unsafe fn AsNumber(mut self) -> f64 {
        match self.type_() {
            Self::kSmi => *self.smi_() as f64,
            Self::kHeapNumber => *self.number_(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn AsBigInt(mut self) -> AstBigInt { *self.bigint_() }

    #[inline]
    pub unsafe fn IsRawString(self) -> bool { self.type_() as i32 == Self::kString as i32 }

    #[inline]
    pub unsafe fn AsRawString(this: *mut Self) -> *const AstRawString { (*this).string_ }

    #[inline]
    pub unsafe fn AsConsString(this: *mut Self) -> *mut AstConsString { *(*this).cons_string_() }

    #[inline]
    pub unsafe fn ToBooleanIsFalse(this: *const Self) -> bool { !Self::ToBooleanIsTrue(this) }

    #[inline]
    pub unsafe fn new_i32(smi: i32, position: i32) -> Self {
        let mut this =
            Self { base: Expression::new(position, AstNode::kLiteral), string_: std::ptr::null::<AstRawString>() };
        *this.smi_() = smi;
        this.base.base.bit_field_ = BitField_Type_7_4::update(this.base.base.bit_field_, Self::kSmi);
        this
    }

    #[inline]
    pub unsafe fn new(number: f64, position: i32) -> Self {
        let mut this =
            Self { base: Expression::new(position, AstNode::kLiteral), string_: std::ptr::null::<AstRawString>() };
        *this.number_() = number;
        this.base.base.bit_field_ = BitField_Type_7_4::update(this.base.base.bit_field_, Self::kHeapNumber);
        this
    }

    #[inline]
    pub unsafe fn new_AstBigInt(bigint: AstBigInt, position: i32) -> Self {
        let mut this =
            Self { base: Expression::new(position, AstNode::kLiteral), string_: std::ptr::null::<AstRawString>() };
        *this.bigint_() = bigint;
        this.base.base.bit_field_ = BitField_Type_7_4::update(this.base.base.bit_field_, Self::kBigInt);
        this
    }

    #[inline]
    pub unsafe fn new_AstRawString_ptr(string: *const AstRawString, position: i32) -> Self {
        let mut this = Self { base: Expression::new(position, AstNode::kLiteral), string_: string };
        this.base.base.bit_field_ = BitField_Type_7_4::update(this.base.base.bit_field_, Self::kString);
        this
    }

    #[inline]
    pub unsafe fn new_AstConsString_ptr(string: *mut AstConsString, position: i32) -> Self {
        let mut this =
            Self { base: Expression::new(position, AstNode::kLiteral), string_: std::ptr::null::<AstRawString>() };
        *this.cons_string_() = string;
        this.base.base.bit_field_ = BitField_Type_7_4::update(this.base.base.bit_field_, Self::kConsString);
        this
    }

    #[inline]
    pub unsafe fn new_bool(boolean: bool, position: i32) -> Self {
        let mut this =
            Self { base: Expression::new(position, AstNode::kLiteral), string_: std::ptr::null::<AstRawString>() };
        *this.boolean_() = boolean;
        this.base.base.bit_field_ = BitField_Type_7_4::update(this.base.base.bit_field_, Self::kBoolean);
        this
    }

    #[inline]
    pub unsafe fn new_Type(type_: Literal_Type, position: i32) -> Self {
        let mut this =
            Self { base: Expression::new(position, AstNode::kLiteral), string_: std::ptr::null::<AstRawString>() };
        this.base.base.bit_field_ = BitField_Type_7_4::update(this.base.base.bit_field_, type_);
        this
    }
}

// Base class for literals that need space in the type feedback vector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaterializedLiteral {
    pub base: Expression,
}

impl MaterializedLiteral {
    #[inline]
    pub unsafe fn new(pos: i32, type_: AstNode_NodeType) -> Self { Self { base: Expression::new(pos, type_) } }
}

// Node for capturing a regexp literal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpLiteral {
    pub base: MaterializedLiteral,
    pub flags_: i32,
    pub pattern_: *const AstRawString,
}

impl RegExpLiteral {
    #[inline]
    pub unsafe fn pattern(this: *const Self) -> DirectHandle_InternalizedString {
        DirectHandle_InternalizedString::new_InternalizedString(AstRawString::string((*this).pattern_))
    }

    #[inline]
    pub unsafe fn raw_pattern(this: *const Self) -> *const AstRawString { (*this).pattern_ }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> i32 { (*this).flags_ }

    #[inline]
    pub unsafe fn new(pattern: *const AstRawString, flags: i32, pos: i32) -> Self {
        Self { base: MaterializedLiteral::new(pos, AstNode::kRegExpLiteral), flags_: flags, pattern_: pattern }
    }
}

// Base class for Array and Object literals
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateLiteral {
    pub base: MaterializedLiteral,
}

pub type AggregateLiteral_Flags = u32;
impl AggregateLiteral {
    pub const kNoFlags: AggregateLiteral_Flags = 0;
    pub const kIsShallow: AggregateLiteral_Flags = 1;
    pub const kDisableAllocationSiteTracking: AggregateLiteral_Flags = 1 << 1;
    pub const kNeedsInitialAllocationSite: AggregateLiteral_Flags = 1 << 2;

    #[inline]
    pub unsafe fn new(pos: i32, type_: AstNode_NodeType) -> Self { Self { base: MaterializedLiteral::new(pos, type_) } }
}

// Base class for build literal boilerplate, providing common code for handling
// nested subliterals.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiteralBoilerplateBuilder {
    pub bit_field_: u32,
}

pub type LiteralBoilerplateBuilder_DepthKind = u32;
impl LiteralBoilerplateBuilder {
    pub const kUninitialized: LiteralBoilerplateBuilder_DepthKind = 0;
    pub const kShallow: LiteralBoilerplateBuilder_DepthKind = 1;
    pub const kNotShallow: LiteralBoilerplateBuilder_DepthKind = 2;

    #[inline]
    pub unsafe fn is_initialized(self) -> bool {
        Self::kUninitialized as i32 != BitField_DepthKind_0_2::decode(self.bit_field_) as i32
    }

    #[inline]
    pub unsafe fn depth(self) -> LiteralBoilerplateBuilder_DepthKind { BitField_DepthKind_0_2::decode(self.bit_field_) }

    #[inline]
    pub unsafe fn is_shallow(self) -> bool { self.depth() as i32 == Self::kShallow as i32 }

    #[inline]
    pub unsafe fn needs_initial_allocation_site(self) -> bool { BitField_bool_2_1::decode(self.bit_field_) }

    #[inline]
    pub unsafe fn ComputeFlags(self) -> i32 {
        let mut flags = AggregateLiteral::kNoFlags as i32;
        if self.is_shallow() {
            flags |= AggregateLiteral::kIsShallow as i32;
        }
        if self.needs_initial_allocation_site() {
            flags |= AggregateLiteral::kNeedsInitialAllocationSite as i32;
        }
        flags
    }

    // An AggregateLiteral is simple if the values consist of only
    // constants and simple object and array literals.
    #[inline]
    pub unsafe fn is_simple(self) -> bool { BitField_bool_3_1::decode(self.bit_field_) }

    #[inline]
    pub unsafe fn boilerplate_descriptor_kind(self) -> ElementsKind {
        BitField_ElementsKind_4_3::decode(self.bit_field_)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            bit_field_: BitField_DepthKind_0_2::encode(Self::kUninitialized)
                | BitField_bool_2_1::encode(false)
                | BitField_bool_3_1::encode(false)
                | BitField_ElementsKind_4_3::encode(FIRST_FAST_ELEMENTS_KIND),
        }
    }

    #[inline]
    pub unsafe fn set_is_simple(this: *mut Self, is_simple: bool) {
        (*this).bit_field_ = BitField_bool_3_1::update((*this).bit_field_, is_simple);
    }

    #[inline]
    pub unsafe fn set_boilerplate_descriptor_kind(this: *mut Self, kind: ElementsKind) {
        (*this).bit_field_ = BitField_ElementsKind_4_3::update((*this).bit_field_, kind);
    }

    #[inline]
    pub unsafe fn set_depth(this: *mut Self, depth: LiteralBoilerplateBuilder_DepthKind) {
        (*this).bit_field_ = BitField_DepthKind_0_2::update((*this).bit_field_, depth);
    }

    #[inline]
    pub unsafe fn set_needs_initial_allocation_site(this: *mut Self, required: bool) {
        (*this).bit_field_ = BitField_bool_2_1::update((*this).bit_field_, required);
    }
}

// Common supertype for ObjectLiteralProperty and ClassLiteralProperty
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiteralProperty {
    pub key_and_is_computed_name_: PointerWithPayload_Expression_bool_1,
    pub value_: *mut Expression,
}

impl LiteralProperty {
    #[inline]
    pub unsafe fn key(self) -> *mut Expression { self.key_and_is_computed_name_.GetPointer() }

    #[inline]
    pub unsafe fn value(self) -> *mut Expression { self.value_ }

    #[inline]
    pub unsafe fn is_computed_name(self) -> bool { self.key_and_is_computed_name_.GetPayload() }

    #[inline]
    pub unsafe fn new(key: *mut Expression, value: *mut Expression, is_computed_name: bool) -> Self {
        Self {
            key_and_is_computed_name_: PointerWithPayload_Expression_bool_1::new(key, is_computed_name),
            value_: value,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectLiteralProperty {
    pub base: LiteralProperty,
    pub kind_: ObjectLiteralProperty_Kind,
    pub emit_store_: bool,
    pub is_first_instance_of_key_: bool,
    pub is_complementary_accessor_candidate_: bool,
    pub value_index_: i32,
}

pub type ObjectLiteralProperty_Kind = u8;
impl ObjectLiteralProperty {
    pub const CONSTANT: ObjectLiteralProperty_Kind = 0;
    pub const COMPUTED: ObjectLiteralProperty_Kind = 1;
    pub const MATERIALIZED_LITERAL: ObjectLiteralProperty_Kind = 2;
    pub const GETTER: ObjectLiteralProperty_Kind = 3;
    pub const SETTER: ObjectLiteralProperty_Kind = 4;
    pub const PROTOTYPE: ObjectLiteralProperty_Kind = 5;
    pub const SPREAD: ObjectLiteralProperty_Kind = 6;

    #[inline]
    pub unsafe fn kind(this: *const Self) -> ObjectLiteralProperty_Kind { (*this).kind_ }

    // For the first instance of a property name in an object literal (by
    // insertion order), this is the index of the last instance. The last
    // instance is the one that provides the value actually serialized into the
    // boilerplate.
    #[inline]
    pub unsafe fn set_last_instance_index(this: *mut Self, index: i32) { (*this).value_index_ = index; }

    #[inline]
    pub unsafe fn last_instance_index(this: *const Self) -> i32 { (*this).value_index_ }

    #[inline]
    pub unsafe fn set_is_first_instance_of_key(this: *mut Self, is_first: bool) {
        (*this).is_first_instance_of_key_ = is_first;
    }

    #[inline]
    pub unsafe fn is_first_instance_of_key(this: *const Self) -> bool { (*this).is_first_instance_of_key_ }

    // For an instance of a property name in an object literal, this indicates
    // whether the last instance of this property name is an accessor that can
    // still be paired with a complementary accessor earlier in the object
    // literal.
    #[inline]
    pub unsafe fn set_is_complementary_accessor_candidate(this: *mut Self, is_candidate: bool) {
        (*this).is_complementary_accessor_candidate_ = is_candidate;
    }

    #[inline]
    pub unsafe fn is_complementary_accessor_candidate(this: *const Self) -> bool {
        (*this).is_complementary_accessor_candidate_
    }

    #[inline]
    pub unsafe fn IsNullPrototype(this: *const Self) -> bool {
        Self::IsPrototype(this) && Expression::IsNullLiteral((*this).base.value())
    }

    #[inline]
    pub unsafe fn IsPrototype(this: *const Self) -> bool { Self::kind(this) == Self::PROTOTYPE }
}

// class for build object boilerplate
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectLiteralBoilerplateBuilder {
    pub base: LiteralBoilerplateBuilder,
    pub properties_: *mut ZoneList_ObjectLiteralProperty_ptr,
    pub boilerplate_properties_: u32,
    pub boilerplate_description_: Handle_ObjectBoilerplateDescription,
}

impl ObjectLiteralBoilerplateBuilder {
    #[inline]
    pub unsafe fn new(
        properties: *mut ZoneList_ObjectLiteralProperty_ptr,
        boilerplate_properties: u32,
        has_rest_property: bool,
    ) -> Self {
        let mut this = Self {
            base: LiteralBoilerplateBuilder::new(),
            properties_: properties,
            boilerplate_properties_: boilerplate_properties,
            boilerplate_description_: Handle_ObjectBoilerplateDescription::new(),
        };
        this.base.bit_field_ |= BitField_bool_7_1::encode(false)
            | BitField_bool_8_1::encode(has_rest_property)
            | BitField_bool_9_1::encode(false)
            | BitField_bool_10_1::encode(false);
        this
    }

    #[inline]
    pub unsafe fn boilerplate_description(this: *const Self) -> DirectHandle_ObjectBoilerplateDescription {
        DirectHandle_ObjectBoilerplateDescription::new_ObjectBoilerplateDescription((*this).boilerplate_description_)
    }

    #[inline]
    pub unsafe fn properties_count(this: *const Self) -> i32 { (*this).boilerplate_properties_ as i32 }

    #[inline]
    pub unsafe fn properties(this: *const Self) -> *const ZoneList_ObjectLiteralProperty_ptr { (*this).properties_ }

    #[inline]
    pub unsafe fn has_elements(this: *const Self) -> bool { BitField_bool_7_1::decode((*this).base.bit_field_) }

    #[inline]
    pub unsafe fn has_rest_property(this: *const Self) -> bool { BitField_bool_8_1::decode((*this).base.bit_field_) }

    #[inline]
    pub unsafe fn fast_elements(this: *const Self) -> bool { BitField_bool_9_1::decode((*this).base.bit_field_) }

    #[inline]
    pub unsafe fn has_null_prototype(this: *const Self) -> bool { BitField_bool_10_1::decode((*this).base.bit_field_) }

    // Get the boilerplate description, populating it if necessary.
    #[inline]
    pub unsafe fn GetOrBuildBoilerplateDescription_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
    ) -> Handle_ObjectBoilerplateDescription {
        if (*this).boilerplate_description_.base.is_null() {
            Self::BuildBoilerplateDescription_Isolate(this, isolate);
        }
        (*this).boilerplate_description_
    }

    #[inline]
    pub unsafe fn GetOrBuildBoilerplateDescription_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) -> Handle_ObjectBoilerplateDescription {
        if (*this).boilerplate_description_.base.is_null() {
            Self::BuildBoilerplateDescription_LocalIsolate(this, isolate);
        }
        (*this).boilerplate_description_
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        !Self::has_elements(this)
            && Self::properties_count(this) == 0
            && ZoneList_ObjectLiteralProperty_ptr::length(Self::properties(this)) == 0
    }

    #[inline]
    pub unsafe fn IsEmptyObjectLiteral(this: *const Self) -> bool {
        Self::is_empty(this) && !Self::has_null_prototype(this)
    }

    #[inline]
    pub unsafe fn set_has_elements(this: *mut Self, has_elements: bool) {
        (*this).base.bit_field_ = BitField_bool_7_1::update((*this).base.bit_field_, has_elements);
    }

    #[inline]
    pub unsafe fn set_fast_elements(this: *mut Self, fast_elements: bool) {
        (*this).base.bit_field_ = BitField_bool_9_1::update((*this).base.bit_field_, fast_elements);
    }

    #[inline]
    pub unsafe fn set_has_null_protoype(this: *mut Self, has_null_prototype: bool) {
        (*this).base.bit_field_ = BitField_bool_10_1::update((*this).base.bit_field_, has_null_prototype);
    }
}

// An object literal has a boilerplate object that is used
// for minimizing the work when constructing it at runtime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectLiteral {
    pub base: AggregateLiteral,
    pub properties_: ZoneList_ObjectLiteralProperty_ptr,
    pub home_object_: *mut Variable,
    pub builder_: ObjectLiteralBoilerplateBuilder,
}

pub type ObjectLiteral_Flags = u32;
impl ObjectLiteral {
    pub const kFastElements: ObjectLiteral_Flags = 1 << 3;
    pub const kHasNullPrototype: ObjectLiteral_Flags = 1 << 4;

    #[inline]
    pub unsafe fn properties(this: *mut Self) -> *mut ZoneList_ObjectLiteralProperty_ptr {
        &raw mut (*this).properties_
    }

    #[inline]
    pub unsafe fn builder_const(this: *const Self) -> *const ObjectLiteralBoilerplateBuilder {
        &raw const (*this).builder_
    }

    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut ObjectLiteralBoilerplateBuilder { &raw mut (*this).builder_ }

    #[inline]
    pub unsafe fn home_object(this: *const Self) -> *mut Variable { (*this).home_object_ }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        properties: *const ScopedList_6af2,
        boilerplate_properties: u32,
        pos: i32,
        has_rest_property: bool,
        home_object: *mut Variable,
    ) {
        *(this as *mut AggregateLiteral) = AggregateLiteral::new(pos, AstNode::kObjectLiteral);
        (*this).properties_ = ZoneList_ObjectLiteralProperty_ptr::new_Vector_const_ObjectLiteralProperty_ptr(
            ScopedList_6af2::ToConstVector(properties),
            zone,
        );
        (*this).home_object_ = home_object;
        (*this).builder_ = ObjectLiteralBoilerplateBuilder::new(
            &raw mut (*this).properties_,
            boilerplate_properties,
            has_rest_property,
        );
    }
}

// class for build boilerplate for array literal, including
// array_literal, spread call elements
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayLiteralBoilerplateBuilder {
    pub base: LiteralBoilerplateBuilder,
    pub values_: *const ZoneList_Expression_ptr,
    pub first_spread_index_: i32,
    pub boilerplate_description_: Handle_ArrayBoilerplateDescription,
}

impl ArrayLiteralBoilerplateBuilder {
    #[inline]
    pub unsafe fn new(values: *const ZoneList_Expression_ptr, first_spread_index: i32) -> Self {
        Self {
            base: LiteralBoilerplateBuilder::new(),
            values_: values,
            first_spread_index_: first_spread_index,
            boilerplate_description_: Handle_ArrayBoilerplateDescription::new(),
        }
    }

    #[inline]
    pub unsafe fn boilerplate_description(this: *const Self) -> DirectHandle_ArrayBoilerplateDescription {
        DirectHandle_ArrayBoilerplateDescription::new_ArrayBoilerplateDescription((*this).boilerplate_description_)
    }

    // Assemble bitfield of flags for the CreateArrayLiteral helper.
    #[inline]
    pub unsafe fn ComputeFlags(this: *const Self) -> i32 { (*this).base.ComputeFlags() }

    #[inline]
    pub unsafe fn first_spread_index(this: *const Self) -> i32 { (*this).first_spread_index_ }

    // Get the boilerplate description, populating it if necessary.
    #[inline]
    pub unsafe fn GetOrBuildBoilerplateDescription_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
    ) -> Handle_ArrayBoilerplateDescription {
        if (*this).boilerplate_description_.base.is_null() {
            Self::BuildBoilerplateDescription_Isolate(this, isolate);
        }
        (*this).boilerplate_description_
    }

    #[inline]
    pub unsafe fn GetOrBuildBoilerplateDescription_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) -> Handle_ArrayBoilerplateDescription {
        if (*this).boilerplate_description_.base.is_null() {
            Self::BuildBoilerplateDescription_LocalIsolate(this, isolate);
        }
        (*this).boilerplate_description_
    }
}

// An array literal has a literals object that is used
// for minimizing the work when constructing it at runtime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayLiteral {
    pub base: AggregateLiteral,
    pub values_: ZoneList_Expression_ptr,
    pub builder_: ArrayLiteralBoilerplateBuilder,
}

impl ArrayLiteral {
    #[inline]
    pub unsafe fn values(this: *const Self) -> *const ZoneList_Expression_ptr { &raw const (*this).values_ }

    #[inline]
    pub unsafe fn builder_const(this: *const Self) -> *const ArrayLiteralBoilerplateBuilder {
        &raw const (*this).builder_
    }

    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut ArrayLiteralBoilerplateBuilder { &raw mut (*this).builder_ }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        values: *const ScopedList_Expression_ptr_void_ptr,
        first_spread_index: i32,
        pos: i32,
    ) {
        *(this as *mut AggregateLiteral) = AggregateLiteral::new(pos, AstNode::kArrayLiteral);
        (*this).values_ = ZoneList_Expression_ptr::new_Vector_const_Expression_ptr(
            ScopedList_Expression_ptr_void_ptr::ToConstVector(values),
            zone,
        );
        (*this).builder_ = ArrayLiteralBoilerplateBuilder::new(&raw const (*this).values_, first_spread_index);
    }
}

pub type HoleCheckMode = i32;
pub mod hole_check_mode {
    pub const kRequired: i32 = 0;
    pub const kElided: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThisExpression {
    pub base: Expression,
}

impl ThisExpression {
    #[inline]
    pub unsafe fn new(pos: i32) -> Self { Self { base: Expression::new(pos, AstNode::kThisExpression) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableProxy {
    pub base: Expression,
    pub raw_name_: *const AstRawString,
    pub next_unresolved_: *mut VariableProxy,
}

impl VariableProxy {
    #[inline(always)]
    pub unsafe fn var_(&self) -> *mut *mut Variable { (&raw const *self as *mut u8).add(8) as *mut *mut Variable }
}

impl VariableProxy {
    #[inline]
    pub unsafe fn IsValidReferenceExpression(this: *const Self) -> bool { !Self::is_new_target(this) }

    #[inline]
    pub unsafe fn name(this: *const Self) -> DirectHandle_InternalizedString {
        DirectHandle_InternalizedString::new_InternalizedString(AstRawString::string(Self::raw_name(this)))
    }

    #[inline]
    pub unsafe fn raw_name(this: *const Self) -> *const AstRawString {
        if Self::is_resolved(this) { Variable::raw_name(*(*this).var_()) } else { (*this).raw_name_ }
    }

    #[inline]
    pub unsafe fn var(this: *const Self) -> *mut Variable { *(*this).var_() }

    #[inline]
    pub unsafe fn set_var(this: *mut Self, v: *mut Variable) { *(*this).var_() = v; }

    #[inline]
    pub unsafe fn location(this: *mut Self) -> Scanner_Location {
        Scanner_Location::new_i32(
            (*this).base.base.position(),
            (*this).base.base.position().wrapping_add(AstRawString::length(Self::raw_name(this))),
        )
    }

    #[inline]
    pub unsafe fn is_assigned(this: *const Self) -> bool { BitField_bool_7_1::decode((*this).base.base.bit_field_) }

    #[inline]
    pub unsafe fn set_is_assigned(this: *mut Self) {
        (*this).base.base.bit_field_ = BitField_bool_7_1::update((*this).base.base.bit_field_, true);
        if Self::is_resolved(this) {
            Variable::SetMaybeAssigned(Self::var(this));
        }
    }

    #[inline]
    pub unsafe fn clear_is_assigned(this: *mut Self) {
        (*this).base.base.bit_field_ = BitField_bool_7_1::update((*this).base.base.bit_field_, false);
    }

    #[inline]
    pub unsafe fn is_resolved(this: *const Self) -> bool { BitField_bool_8_1::decode((*this).base.base.bit_field_) }

    #[inline]
    pub unsafe fn set_is_resolved(this: *mut Self) {
        (*this).base.base.bit_field_ = BitField_bool_8_1::update((*this).base.base.bit_field_, true);
    }

    #[inline]
    pub unsafe fn is_new_target(this: *const Self) -> bool { BitField_bool_10_1::decode((*this).base.base.bit_field_) }

    #[inline]
    pub unsafe fn set_is_new_target(this: *mut Self) {
        (*this).base.base.bit_field_ = BitField_bool_10_1::update((*this).base.base.bit_field_, true);
    }

    #[inline]
    pub unsafe fn hole_check_mode(this: *const Self) -> HoleCheckMode {
        let mode = BitField_HoleCheckMode_12_1::decode((*this).base.base.bit_field_);
        mode
    }

    #[inline]
    pub unsafe fn set_needs_hole_check(this: *mut Self) {
        (*this).base.base.bit_field_ =
            BitField_HoleCheckMode_12_1::update((*this).base.base.bit_field_, hole_check_mode::kRequired);
    }

    #[inline]
    pub unsafe fn clear_needs_hole_check(this: *mut Self, var: *mut Variable) {
        (*this).base.base.bit_field_ =
            BitField_HoleCheckMode_12_1::update((*this).base.base.bit_field_, hole_check_mode::kElided);
    }

    #[inline]
    pub unsafe fn IsPrivateName(this: *const Self) -> bool { AstRawString::IsPrivateName(Self::raw_name(this)) }
}

pub type VariableProxy_BindingMode = i32;
pub mod variable_proxy_binding_mode {
    pub const kMarkUse: i32 = 0;
    pub const kNoMarkUse: i32 = 1;
}

impl VariableProxy {
    #[inline(always)]
    pub unsafe fn next_unresolved(this: *mut Self) -> *mut Self { (*this).next_unresolved_ }

    #[inline(always)]
    pub unsafe fn is_removed_from_unresolved(this: *const Self) -> bool {
        BitField_bool_9_1::decode((*this).base.base.bit_field_)
    }

    #[inline]
    pub unsafe fn mark_removed_from_unresolved(this: *mut Self) {
        (*this).base.base.bit_field_ = BitField_bool_9_1::update((*this).base.base.bit_field_, true);
    }

    #[inline]
    pub unsafe fn is_home_object(this: *const Self) -> bool { BitField_bool_11_1::decode((*this).base.base.bit_field_) }

    #[inline]
    pub unsafe fn set_is_home_object(this: *mut Self) {
        (*this).base.base.bit_field_ = BitField_bool_11_1::update((*this).base.base.bit_field_, true);
    }
}

// Provides filtered access to the unresolved variable proxy threaded list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableProxy_UnresolvedNext {
    pub _empty: u8,
}

impl VariableProxy_UnresolvedNext {
    #[inline]
    pub unsafe fn filter(t: *mut *mut VariableProxy) -> *mut *mut VariableProxy {
        let mut n = t;
        // Skip over possibly removed values.
        while !(*n).is_null() && VariableProxy::is_removed_from_unresolved(*n) {
            n = VariableProxy::next(*n);
        }
        n
    }

    #[inline]
    pub unsafe fn start(head: *mut *mut VariableProxy) -> *mut *mut VariableProxy { Self::filter(head) }

    #[inline]
    pub unsafe fn next(t: *mut VariableProxy) -> *mut *mut VariableProxy { Self::filter(VariableProxy::next(t)) }
}

impl VariableProxy {
    #[inline]
    pub unsafe fn new(name: *const AstRawString, variable_kind: VariableKind, start_position: i32) -> Self {
        let mut this = Self {
            base: Expression::new(start_position, AstNode::kVariableProxy),
            raw_name_: name,
            next_unresolved_: std::ptr::null_mut::<Self>(),
        };
        this.base.base.bit_field_ |= BitField_bool_7_1::encode(false)
            | BitField_bool_8_1::encode(false)
            | BitField_bool_9_1::encode(false)
            | BitField_bool_11_1::encode(false)
            | BitField_HoleCheckMode_12_1::encode(hole_check_mode::kElided);
        this
    }

    #[inline(always)]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next_unresolved_ }
}

// Wraps an optional chain to provide a wrapper for jump labels.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalChain {
    pub base: Expression,
    pub expression_: *mut Expression,
}

impl OptionalChain {
    #[inline]
    pub unsafe fn expression(self) -> *mut Expression { self.expression_ }

    #[inline]
    pub unsafe fn new(expression: *mut Expression) -> Self {
        Self { base: Expression::new(0, AstNode::kOptionalChain), expression_: expression }
    }
}

// Assignments to a property will use one of several types of property access.
// Otherwise, the assignment is to a non-property (a global, a local slot, a
// parameter slot, or a destructuring pattern).
pub type AssignType = u32;
pub const NON_PROPERTY: AssignType = 0;
pub const NAMED_PROPERTY: AssignType = 1;
pub const KEYED_PROPERTY: AssignType = 2;
pub const NAMED_SUPER_PROPERTY: AssignType = 3;
pub const KEYED_SUPER_PROPERTY: AssignType = 4;
pub const PRIVATE_METHOD: AssignType = 5;
pub const PRIVATE_GETTER_ONLY: AssignType = 6;
pub const PRIVATE_SETTER_ONLY: AssignType = 7;
pub const PRIVATE_GETTER_AND_SETTER: AssignType = 8;
pub const PRIVATE_DEBUG_DYNAMIC: AssignType = 9;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Property {
    pub base: Expression,
    pub obj_: *mut Expression,
    pub key_: *mut Expression,
}

impl Property {
    #[inline]
    pub unsafe fn is_optional_chain_link(this: *const Self) -> bool {
        BitField_bool_7_1::decode((*this).base.base.bit_field_)
    }

    #[inline]
    pub unsafe fn obj(this: *const Self) -> *mut Expression { (*this).obj_ }

    #[inline]
    pub unsafe fn key(this: *const Self) -> *mut Expression { (*this).key_ }

    #[inline]
    pub unsafe fn IsSuperAccess(this: *mut Self) -> bool { (*Self::obj(this)).base.IsSuperPropertyReference() }

    #[inline]
    pub unsafe fn IsPrivateReference(this: *const Self) -> bool { Expression::IsPrivateName(Self::key(this)) }

    // Returns the properties assign type.
    #[inline]
    pub unsafe fn GetAssignType(property: *mut Self) -> AssignType {
        if property.is_null() {
            return NON_PROPERTY;
        }
        if Self::IsPrivateReference(property) {
            let proxy = AstNode::AsVariableProxy(Self::key(property) as *mut AstNode);
            let var = VariableProxy::var(proxy);
            match Variable::mode(var) {
                variable_mode::kPrivateMethod => return PRIVATE_METHOD,
                variable_mode::kConst => return KEYED_PROPERTY,
                variable_mode::kPrivateGetterOnly => return PRIVATE_GETTER_ONLY,
                variable_mode::kPrivateSetterOnly => return PRIVATE_SETTER_ONLY,
                variable_mode::kPrivateGetterAndSetter => return PRIVATE_GETTER_AND_SETTER,
                variable_mode::kDynamic => {
                    // From debug-evaluate.
                    return PRIVATE_DEBUG_DYNAMIC;
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        let super_access = Self::IsSuperAccess(property);
        if Expression::IsPropertyName(Self::key(property)) {
            if super_access { NAMED_SUPER_PROPERTY } else { NAMED_PROPERTY }
        } else if super_access {
            KEYED_SUPER_PROPERTY
        } else {
            KEYED_PROPERTY
        }
    }

    #[inline]
    pub unsafe fn new(obj: *mut Expression, key: *mut Expression, pos: i32, optional_chain: bool) -> Self {
        let mut this = Self { base: Expression::new(pos, AstNode::kProperty), obj_: obj, key_: key };
        this.base.base.bit_field_ |= BitField_bool_7_1::encode(optional_chain);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBase {
    pub base: Expression,
    pub expression_: *mut Expression,
    pub arguments_: ZoneList_Expression_ptr,
}

impl CallBase {
    #[inline]
    pub unsafe fn expression(this: *const Self) -> *mut Expression { (*this).expression_ }

    #[inline]
    pub unsafe fn arguments(this: *const Self) -> *const ZoneList_Expression_ptr { &raw const (*this).arguments_ }
}

pub type CallBase_SpreadPosition = u32;
impl CallBase {
    pub const kNoSpread: CallBase_SpreadPosition = 0;
    pub const kHasFinalSpread: CallBase_SpreadPosition = 1;
    pub const kHasNonFinalSpread: CallBase_SpreadPosition = 2;

    #[inline]
    pub unsafe fn spread_position(this: *const Self) -> CallBase_SpreadPosition {
        BitField_SpreadPosition_7_2::decode((*this).base.base.bit_field_)
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        type_: AstNode_NodeType,
        expression: *mut Expression,
        arguments: *const ScopedList_Expression_ptr_void_ptr,
        pos: i32,
        has_spread: bool,
    ) {
        *(this as *mut Expression) = Expression::new(pos, type_);
        (*this).expression_ = expression;
        (*this).arguments_ = ZoneList_Expression_ptr::new_Vector_const_Expression_ptr(
            ScopedList_Expression_ptr_void_ptr::ToConstVector(arguments),
            zone,
        );
        if has_spread {
            Self::ComputeSpreadPosition(this);
        } else {
            (*this).base.base.bit_field_ |= BitField_SpreadPosition_7_2::encode(Self::kNoSpread);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Call {
    pub base: CallBase,
}

impl Call {
    #[inline]
    pub unsafe fn is_possibly_eval(this: *const Self) -> bool {
        BitField_u32_11_20::decode((*this).base.base.base.bit_field_) > 0
    }

    #[inline]
    pub unsafe fn is_tagged_template(this: *const Self) -> bool {
        BitField_bool_9_1::decode((*this).base.base.base.bit_field_)
    }

    #[inline]
    pub unsafe fn is_optional_chain_link(this: *const Self) -> bool {
        BitField_bool_10_1::decode((*this).base.base.base.bit_field_)
    }

    #[inline]
    pub unsafe fn eval_scope_info_index(this: *const Self) -> u32 {
        BitField_u32_11_20::decode((*this).base.base.base.bit_field_)
    }

    #[inline]
    pub unsafe fn adjust_eval_scope_info_index(this: *mut Self, delta: i32) {
        (*this).base.base.base.bit_field_ = BitField_u32_11_20::update(
            (*this).base.base.base.bit_field_,
            Self::eval_scope_info_index(this).wrapping_add(delta as u32),
        );
    }
}

pub type Call_CallType = u32;
impl Call {
    pub const GLOBAL_CALL: Call_CallType = 0;
    pub const WITH_CALL: Call_CallType = 1;
    pub const NAMED_PROPERTY_CALL: Call_CallType = 2;
    pub const KEYED_PROPERTY_CALL: Call_CallType = 3;
    pub const NAMED_OPTIONAL_CHAIN_PROPERTY_CALL: Call_CallType = 4;
    pub const KEYED_OPTIONAL_CHAIN_PROPERTY_CALL: Call_CallType = 5;
    pub const NAMED_SUPER_PROPERTY_CALL: Call_CallType = 6;
    pub const KEYED_SUPER_PROPERTY_CALL: Call_CallType = 7;
    pub const PRIVATE_CALL: Call_CallType = 8;
    pub const PRIVATE_OPTIONAL_CHAIN_CALL: Call_CallType = 9;
    pub const SUPER_CALL: Call_CallType = 10;
    pub const OTHER_CALL: Call_CallType = 11;
}

pub type Call_TaggedTemplateTag = i32;
pub mod call_tagged_template_tag {
    pub const kTrue: i32 = 0;
}

impl Call {
    #[inline]
    pub unsafe fn ctor_bool(
        this: *mut Self,
        zone: *mut Zone,
        expression: *mut Expression,
        arguments: *const ScopedList_Expression_ptr_void_ptr,
        pos: i32,
        has_spread: bool,
        eval_scope_info_index: i32,
        optional_chain: bool,
    ) {
        CallBase::ctor(this as *mut CallBase, zone, AstNode::kCall, expression, arguments, pos, has_spread);
        (*this).base.base.base.bit_field_ |= BitField_bool_9_1::encode(false)
            | BitField_bool_10_1::encode(optional_chain)
            | BitField_u32_11_20::encode(eval_scope_info_index as u32);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        expression: *mut Expression,
        arguments: *const ScopedList_Expression_ptr_void_ptr,
        pos: i32,
        tag: Call_TaggedTemplateTag,
    ) {
        CallBase::ctor(this as *mut CallBase, zone, AstNode::kCall, expression, arguments, pos, false);
        (*this).base.base.base.bit_field_ |=
            BitField_bool_9_1::encode(true) | BitField_bool_10_1::encode(false) | BitField_u32_11_20::encode(0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallNew {
    pub base: CallBase,
}

impl CallNew {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        expression: *mut Expression,
        arguments: *const ScopedList_Expression_ptr_void_ptr,
        pos: i32,
        has_spread: bool,
    ) {
        CallBase::ctor(this as *mut CallBase, zone, AstNode::kCallNew, expression, arguments, pos, has_spread);
    }
}

// SuperCallForwardArgs is not utterable in JavaScript. It is used to
// implement the default derived constructor, which forwards all arguments to
// the super constructor without going through the user-visible spread
// machinery.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuperCallForwardArgs {
    pub base: Expression,
    pub expression_: *mut SuperCallReference,
}

impl SuperCallForwardArgs {
    #[inline]
    pub unsafe fn expression(self) -> *mut SuperCallReference { self.expression_ }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, expression: *mut SuperCallReference, pos: i32) -> Self {
        Self { base: Expression::new(pos, AstNode::kSuperCallForwardArgs), expression_: expression }
    }
}

// The CallRuntime class does not represent any official JavaScript
// language construct. Instead it is used to call a runtime function
// with a set of arguments.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntime {
    pub base: Expression,
    pub function_: *const Runtime_Function,
    pub arguments_: ZoneList_Expression_ptr,
}

impl CallRuntime {
    #[inline]
    pub unsafe fn arguments(this: *const Self) -> *const ZoneList_Expression_ptr { &raw const (*this).arguments_ }

    #[inline]
    pub unsafe fn function(this: *const Self) -> *const Runtime_Function { (*this).function_ }

    #[inline]
    pub unsafe fn new(
        zone: *mut Zone,
        function: *const Runtime_Function,
        arguments: *const ScopedList_Expression_ptr_void_ptr,
        pos: i32,
    ) -> Self {
        Self {
            base: Expression::new(pos, AstNode::kCallRuntime),
            function_: function,
            arguments_: ZoneList_Expression_ptr::new_Vector_const_Expression_ptr(
                ScopedList_Expression_ptr_void_ptr::ToConstVector(arguments),
                zone,
            ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOperation {
    pub base: Expression,
    pub expression_: *mut Expression,
}

impl UnaryOperation {
    #[inline]
    pub unsafe fn op(self) -> Token_Value { BitField_Value_7_7::decode(self.base.base.bit_field_) }

    #[inline]
    pub unsafe fn expression(self) -> *mut Expression { self.expression_ }

    #[inline]
    pub unsafe fn new(op: Token_Value, expression: *mut Expression, pos: i32) -> Self {
        let mut this = Self { base: Expression::new(pos, AstNode::kUnaryOperation), expression_: expression };
        this.base.base.bit_field_ |= BitField_Value_7_7::encode(op);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOperation {
    pub base: Expression,
    pub left_: *mut Expression,
    pub right_: *mut Expression,
}

impl BinaryOperation {
    #[inline]
    pub unsafe fn op(this: *const Self) -> Token_Value { BitField_Value_7_7::decode((*this).base.base.bit_field_) }

    #[inline]
    pub unsafe fn left(this: *const Self) -> *mut Expression { (*this).left_ }

    #[inline]
    pub unsafe fn right(this: *const Self) -> *mut Expression { (*this).right_ }

    #[inline]
    pub unsafe fn new(op: Token_Value, left: *mut Expression, right: *mut Expression, pos: i32) -> Self {
        let mut this = Self { base: Expression::new(pos, AstNode::kBinaryOperation), left_: left, right_: right };
        this.base.base.bit_field_ |= BitField_Value_7_7::encode(op);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NaryOperation {
    pub base: Expression,
    pub first_: *mut Expression,
    pub subsequent_: ZoneVector_NaryOperationEntry,
}

impl NaryOperation {
    #[inline]
    pub unsafe fn op(this: *const Self) -> Token_Value { BitField_Value_7_7::decode((*this).base.base.bit_field_) }

    #[inline]
    pub unsafe fn first(this: *const Self) -> *mut Expression { (*this).first_ }

    #[inline]
    pub unsafe fn subsequent(this: *const Self, index: usize) -> *mut Expression {
        (*ZoneVector_NaryOperationEntry::op_index_const(&raw const (*this).subsequent_, index)).expression
    }

    #[inline]
    pub unsafe fn subsequent_length(this: *const Self) -> usize {
        ZoneVector_NaryOperationEntry::size(&raw const (*this).subsequent_)
    }

    #[inline]
    pub unsafe fn subsequent_op_position(this: *const Self, index: usize) -> i32 {
        (*ZoneVector_NaryOperationEntry::op_index_const(&raw const (*this).subsequent_, index)).op_position
    }

    #[inline]
    pub unsafe fn AddSubsequent(this: *mut Self, mut expr: *mut Expression, mut pos: i32) {
        ZoneVector_NaryOperationEntry::emplace_back_Expression_ptr_ref_i32_ref(
            &raw mut (*this).subsequent_,
            &raw mut expr,
            &raw mut pos,
        );
    }

    #[inline]
    pub unsafe fn last(this: *const Self) -> *mut Expression {
        (*ZoneVector_NaryOperationEntry::op_index_const(
            &raw const (*this).subsequent_,
            ZoneVector_NaryOperationEntry::size(&raw const (*this).subsequent_).wrapping_sub(1),
        ))
        .expression
    }

    #[inline]
    pub unsafe fn UpdateLast(this: *mut Self, expr: *mut Expression) {
        (*ZoneVector_NaryOperationEntry::op_index(
            &raw mut (*this).subsequent_,
            ZoneVector_NaryOperationEntry::size(&raw const (*this).subsequent_).wrapping_sub(1),
        ))
        .expression = expr;
    }

    #[inline]
    pub unsafe fn new(
        zone: *mut Zone,
        op: Token_Value,
        first: *mut Expression,
        initial_subsequent_size: usize,
    ) -> Self {
        let mut this = Self {
            base: Expression::new((*first).base.position(), AstNode::kNaryOperation),
            first_: first,
            subsequent_: ZoneVector_NaryOperationEntry::new(zone),
        };
        this.base.base.bit_field_ |= BitField_Value_7_7::encode(op);
        ZoneVector_NaryOperationEntry::reserve(&raw mut this.subsequent_, initial_subsequent_size);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NaryOperation_NaryOperationEntry {
    pub expression: *mut Expression,
    pub op_position: i32,
}

impl NaryOperation_NaryOperationEntry {
    #[inline]
    pub unsafe fn new(e: *mut Expression, pos: i32) -> Self { Self { expression: e, op_position: pos } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountOperation {
    pub base: Expression,
    pub expression_: *mut Expression,
}

impl CountOperation {
    #[inline]
    pub unsafe fn is_prefix(self) -> bool { BitField_bool_7_1::decode(self.base.base.bit_field_) }

    #[inline]
    pub unsafe fn is_postfix(self) -> bool { !self.is_prefix() }

    #[inline]
    pub unsafe fn op(self) -> Token_Value { BitField_Value_8_7::decode(self.base.base.bit_field_) }

    #[inline]
    pub unsafe fn expression(self) -> *mut Expression { self.expression_ }

    #[inline]
    pub unsafe fn new(op: Token_Value, is_prefix: bool, expr: *mut Expression, pos: i32) -> Self {
        let mut this = Self { base: Expression::new(pos, AstNode::kCountOperation), expression_: expr };
        this.base.base.bit_field_ |= BitField_bool_7_1::encode(is_prefix) | BitField_Value_8_7::encode(op);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareOperation {
    pub base: Expression,
    pub left_: *mut Expression,
    pub right_: *mut Expression,
}

impl CompareOperation {
    #[inline]
    pub unsafe fn op(this: *const Self) -> Token_Value { BitField_Value_7_7::decode((*this).base.base.bit_field_) }

    #[inline]
    pub unsafe fn left(this: *const Self) -> *mut Expression { (*this).left_ }

    #[inline]
    pub unsafe fn right(this: *const Self) -> *mut Expression { (*this).right_ }

    #[inline]
    pub unsafe fn new(op: Token_Value, left: *mut Expression, right: *mut Expression, pos: i32) -> Self {
        let mut this = Self { base: Expression::new(pos, AstNode::kCompareOperation), left_: left, right_: right };
        this.base.base.bit_field_ |= BitField_Value_7_7::encode(op);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Spread {
    pub base: Expression,
    pub expr_pos_: i32,
    pub expression_: *mut Expression,
}

impl Spread {
    #[inline]
    pub unsafe fn expression(this: *const Self) -> *mut Expression { (*this).expression_ }

    #[inline]
    pub unsafe fn new(expression: *mut Expression, pos: i32, expr_pos: i32) -> Self {
        Self { base: Expression::new(pos, AstNode::kSpread), expr_pos_: expr_pos, expression_: expression }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalChain {
    pub base: Expression,
    pub conditional_chain_entries_: ZoneVector_ConditionalChainEntry,
    pub else_expression_: *mut Expression,
}

impl ConditionalChain {
    #[inline]
    pub unsafe fn condition_at(this: *const Self, index: usize) -> *mut Expression {
        (*ZoneVector_ConditionalChainEntry::op_index(&raw const (*this).conditional_chain_entries_, index)).condition
    }

    #[inline]
    pub unsafe fn then_expression_at(this: *const Self, index: usize) -> *mut Expression {
        (*ZoneVector_ConditionalChainEntry::op_index(&raw const (*this).conditional_chain_entries_, index))
            .then_expression
    }

    #[inline]
    pub unsafe fn conditional_chain_length(this: *const Self) -> usize {
        ZoneVector_ConditionalChainEntry::size(&raw const (*this).conditional_chain_entries_)
    }

    #[inline]
    pub unsafe fn else_expression(this: *const Self) -> *mut Expression { (*this).else_expression_ }

    #[inline]
    pub unsafe fn set_else_expression(this: *mut Self, s: *mut Expression) { (*this).else_expression_ = s; }

    #[inline]
    pub unsafe fn AddChainEntry(this: *mut Self, mut cond: *mut Expression, mut then: *mut Expression, mut pos: i32) {
        ZoneVector_ConditionalChainEntry::emplace_back_efa7(
            &raw mut (*this).conditional_chain_entries_,
            &raw mut cond,
            &raw mut then,
            &raw mut pos,
        );
    }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, initial_size: usize, pos: i32) -> Self {
        let mut this = Self {
            base: Expression::new(pos, AstNode::kConditionalChain),
            conditional_chain_entries_: ZoneVector_ConditionalChainEntry::new(zone),
            else_expression_: std::ptr::null_mut::<Expression>(),
        };
        ZoneVector_ConditionalChainEntry::reserve(&raw mut this.conditional_chain_entries_, initial_size);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalChain_ConditionalChainEntry {
    pub condition: *mut Expression,
    pub then_expression: *mut Expression,
    pub condition_position: i32,
}

impl ConditionalChain_ConditionalChainEntry {
    #[inline]
    pub unsafe fn new(cond: *mut Expression, then: *mut Expression, pos: i32) -> Self {
        Self { condition: cond, then_expression: then, condition_position: pos }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Conditional {
    pub base: Expression,
    pub condition_: *mut Expression,
    pub then_expression_: *mut Expression,
    pub else_expression_: *mut Expression,
}

impl Conditional {
    #[inline]
    pub unsafe fn condition(this: *const Self) -> *mut Expression { (*this).condition_ }

    #[inline]
    pub unsafe fn then_expression(this: *const Self) -> *mut Expression { (*this).then_expression_ }

    #[inline]
    pub unsafe fn else_expression(this: *const Self) -> *mut Expression { (*this).else_expression_ }

    #[inline]
    pub unsafe fn new(
        condition: *mut Expression,
        then_expression: *mut Expression,
        else_expression: *mut Expression,
        position: i32,
    ) -> Self {
        Self {
            base: Expression::new(position, AstNode::kConditional),
            condition_: condition,
            then_expression_: then_expression,
            else_expression_: else_expression,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Assignment {
    pub base: Expression,
    pub target_: *mut Expression,
    pub value_: *mut Expression,
}

impl Assignment {
    #[inline]
    pub unsafe fn op(this: *const Self) -> Token_Value { BitField_Value_7_7::decode((*this).base.base.bit_field_) }

    #[inline]
    pub unsafe fn target(this: *const Self) -> *mut Expression { (*this).target_ }

    #[inline]
    pub unsafe fn value(this: *const Self) -> *mut Expression { (*this).value_ }

    // The assignment was generated as part of block-scoped sloppy-mode
    // function hoisting, see
    // https://tc39.es/ecma262/#sec-block-level-function-declarations-web-legacy-compatibility-semantics
    #[inline]
    pub unsafe fn lookup_hoisting_mode(this: *const Self) -> LookupHoistingMode {
        BitField_bool_14_1::decode((*this).base.base.bit_field_) as LookupHoistingMode
    }

    #[inline]
    pub unsafe fn set_lookup_hoisting_mode(this: *mut Self, mode: LookupHoistingMode) {
        (*this).base.base.bit_field_ = BitField_bool_14_1::update((*this).base.base.bit_field_, mode != 0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompoundAssignment {
    pub base: Assignment,
    pub binary_operation_: *mut BinaryOperation,
}

impl CompoundAssignment {
    #[inline]
    pub unsafe fn binary_operation(this: *const Self) -> *mut BinaryOperation { (*this).binary_operation_ }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        op: Token_Value,
        target: *mut Expression,
        value: *mut Expression,
        pos: i32,
        binary_operation: *mut BinaryOperation,
    ) {
        Assignment::ctor(this as *mut Assignment, AstNode::kCompoundAssignment, op, target, value, pos);
        (*this).binary_operation_ = binary_operation;
    }
}

// There are several types of Suspend node:
//
// Yield
// YieldStar
// Await
//
// Our Yield is different from the JS yield in that it "returns" its argument as
// is, without wrapping it in an iterator result object.  Such wrapping, if
// desired, must be done beforehand (see the parser).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Suspend {
    pub base: Expression,
    pub expression_: *mut Expression,
}

// With {kNoControl}, the {Suspend} behaves like yield, except that it never
// throws and never causes the current generator to return. This is used to
// desugar yield*.
// TODO(caitp): remove once yield* desugaring for async generators is handled
// in BytecodeGenerator.
pub type Suspend_OnAbruptResume = u32;
impl Suspend {
    pub const kOnExceptionThrow: Suspend_OnAbruptResume = 0;
    pub const kNoControl: Suspend_OnAbruptResume = 1;

    #[inline]
    pub unsafe fn expression(self) -> *mut Expression { self.expression_ }

    #[inline]
    pub unsafe fn on_abrupt_resume(self) -> Suspend_OnAbruptResume {
        BitField_OnAbruptResume_7_1::decode(self.base.base.bit_field_)
    }

    #[inline]
    pub unsafe fn new(
        node_type: AstNode_NodeType,
        expression: *mut Expression,
        pos: i32,
        on_abrupt_resume: Suspend_OnAbruptResume,
    ) -> Self {
        let mut this = Self { base: Expression::new(pos, node_type), expression_: expression };
        this.base.base.bit_field_ |= BitField_OnAbruptResume_7_1::encode(on_abrupt_resume);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Yield {
    pub base: Suspend,
}

impl Yield {
    #[inline]
    pub unsafe fn new(expression: *mut Expression, pos: i32, on_abrupt_resume: Suspend_OnAbruptResume) -> Self {
        Self { base: Suspend::new(AstNode::kYield, expression, pos, on_abrupt_resume) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YieldStar {
    pub base: Suspend,
}

impl YieldStar {
    #[inline]
    pub unsafe fn new(expression: *mut Expression, pos: i32) -> Self {
        Self { base: Suspend::new(AstNode::kYieldStar, expression, pos, Suspend::kNoControl) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Await {
    pub base: Suspend,
}

impl Await {
    #[inline]
    pub unsafe fn new(expression: *mut Expression, pos: i32) -> Self {
        Self { base: Suspend::new(AstNode::kAwait, expression, pos, Suspend::kOnExceptionThrow) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Throw {
    pub base: Expression,
    pub exception_: *mut Expression,
}

impl Throw {
    #[inline]
    pub unsafe fn exception(self) -> *mut Expression { self.exception_ }

    #[inline]
    pub unsafe fn new(exception: *mut Expression, pos: i32) -> Self {
        Self { base: Expression::new(pos, AstNode::kThrow), exception_: exception }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionLiteral {
    pub base: Expression,
    // expected_property_count_ is the sum of instance fields and properties.
    // It can vary depending on whether a function is lazily or eagerly parsed.
    pub expected_property_count_: i32,
    pub parameter_count_: i32,
    pub function_length_: i32,
    pub function_token_position_: i32,
    pub suspend_count_: i32,
    pub function_literal_id_: i32,
    pub raw_name_: *const AstConsString,
    pub scope_: *mut DeclarationScope,
    pub body_: ZoneList_Statement_ptr,
    pub raw_inferred_name_: *mut AstConsString,
    pub shared_function_info_: Handle_SharedFunctionInfo,
    pub produced_preparse_data_: *mut ProducedPreparseData,
}

pub type FunctionLiteral_ParameterFlag = u8;
impl FunctionLiteral {
    pub const kNoDuplicateParameters: FunctionLiteral_ParameterFlag = 0;
    pub const kHasDuplicateParameters: FunctionLiteral_ParameterFlag = 1;
}

pub type FunctionLiteral_EagerCompileHint = u8;
impl FunctionLiteral {
    pub const kShouldEagerCompile: FunctionLiteral_EagerCompileHint = 0;
    pub const kShouldLazyCompile: FunctionLiteral_EagerCompileHint = 1;

    // Empty handle means that the function does not have a shared name (i.e.
    // the name will be set dynamically after creation of the function closure).
    #[inline]
    pub unsafe fn GetName_Isolate(this: *const Self, isolate: *mut Isolate) -> MaybeHandle_String_ {
        if !(*this).raw_name_.is_null() {
            MaybeHandle_String_::new_String_(AstConsString::AllocateFlat_Isolate((*this).raw_name_, isolate))
        } else {
            MaybeHandle_String_::new()
        }
    }

    #[inline]
    pub unsafe fn GetName_LocalIsolate(this: *const Self, isolate: *mut LocalIsolate) -> MaybeHandle_String_ {
        if !(*this).raw_name_.is_null() {
            MaybeHandle_String_::new_String_(AstConsString::AllocateFlat_LocalIsolate((*this).raw_name_, isolate))
        } else {
            MaybeHandle_String_::new()
        }
    }

    #[inline]
    pub unsafe fn set_raw_name(this: *mut Self, name: *const AstConsString) { (*this).raw_name_ = name; }

    #[inline]
    pub unsafe fn scope(this: *const Self) -> *mut DeclarationScope { (*this).scope_ }

    #[inline]
    pub unsafe fn body(this: *mut Self) -> *mut ZoneList_Statement_ptr { &raw mut (*this).body_ }

    #[inline]
    pub unsafe fn set_function_token_position(this: *mut Self, pos: i32) { (*this).function_token_position_ = pos; }

    #[inline]
    pub unsafe fn function_token_position(this: *const Self) -> i32 { (*this).function_token_position_ }

    #[inline]
    pub unsafe fn is_anonymous_expression(this: *const Self) -> bool {
        Self::syntax_kind(this) == function_syntax_kind::kAnonymousExpression
    }

    #[inline]
    pub unsafe fn is_toplevel(this: *const Self) -> bool {
        Self::function_literal_id(this) == kFunctionLiteralIdTopLevel
    }

    #[inline]
    pub unsafe fn add_expected_properties(this: *mut Self, number_properties: i32) {
        (*this).expected_property_count_ = (*this).expected_property_count_.wrapping_add(number_properties);
    }

    #[inline]
    pub unsafe fn expected_property_count(this: *mut Self) -> i32 { (*this).expected_property_count_ }

    #[inline]
    pub unsafe fn parameter_count(this: *mut Self) -> i32 { (*this).parameter_count_ }

    #[inline]
    pub unsafe fn function_length(this: *mut Self) -> i32 { (*this).function_length_ }

    #[inline]
    pub unsafe fn CanSuspend(this: *mut Self) -> bool {
        if Self::suspend_count(this) > 0 {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn GetInferredName_LocalIsolate_ptr(this: *const Self, isolate: *mut LocalIsolate) -> Handle_String_ {
        AstConsString::GetString_LocalIsolate((*this).raw_inferred_name_, isolate)
    }

    #[inline]
    pub unsafe fn shared_function_info(this: *const Self) -> Handle_SharedFunctionInfo { (*this).shared_function_info_ }

    #[inline]
    pub unsafe fn has_duplicate_parameters(this: *const Self) -> bool {
        BitField_bool_10_1::decode((*this).base.base.bit_field_)
    }

    #[inline]
    pub unsafe fn should_parallel_compile(this: *const Self) -> bool {
        BitField_bool_14_1::decode((*this).base.base.bit_field_)
    }

    #[inline]
    pub unsafe fn set_should_parallel_compile(this: *mut Self) {
        (*this).base.base.bit_field_ = BitField_bool_14_1::update((*this).base.base.bit_field_, true);
    }

    #[inline]
    pub unsafe fn syntax_kind(this: *const Self) -> FunctionSyntaxKind {
        BitField_FunctionSyntaxKind_7_3::decode((*this).base.base.bit_field_)
    }

    #[inline]
    pub unsafe fn IsAnonymousFunctionDefinition(this: *const Self) -> bool { Self::is_anonymous_expression(this) }

    #[inline]
    pub unsafe fn suspend_count(this: *mut Self) -> i32 { (*this).suspend_count_ }

    #[inline]
    pub unsafe fn set_suspend_count(this: *mut Self, suspend_count: i32) { (*this).suspend_count_ = suspend_count; }

    #[inline]
    pub unsafe fn return_position(this: *mut Self) -> i32 {
        Self::start_position(this).max(
            Self::end_position(this).wrapping_sub(if BitField_bool_13_1::decode((*this).base.base.bit_field_) {
                1
            } else {
                0
            }),
        )
    }

    #[inline]
    pub unsafe fn function_literal_id(this: *const Self) -> i32 { (*this).function_literal_id_ }

    #[inline]
    pub unsafe fn set_function_literal_id(this: *mut Self, function_literal_id: i32) {
        (*this).function_literal_id_ = function_literal_id;
    }

    #[inline]
    pub unsafe fn set_requires_instance_members_initializer(this: *mut Self, value: bool) {
        (*this).base.base.bit_field_ = BitField_bool_11_1::update((*this).base.base.bit_field_, value);
    }

    #[inline]
    pub unsafe fn requires_instance_members_initializer(this: *const Self) -> bool {
        BitField_bool_11_1::decode((*this).base.base.bit_field_)
    }

    #[inline]
    pub unsafe fn set_has_static_private_methods_or_accessors(this: *mut Self, value: bool) {
        (*this).base.base.bit_field_ = BitField_bool_12_1::update((*this).base.base.bit_field_, value);
    }

    #[inline]
    pub unsafe fn has_static_private_methods_or_accessors(this: *const Self) -> bool {
        BitField_bool_12_1::decode((*this).base.base.bit_field_)
    }

    #[inline]
    pub unsafe fn produced_preparse_data(this: *const Self) -> *mut ProducedPreparseData {
        (*this).produced_preparse_data_
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        name: *const AstConsString,
        ast_value_factory: *mut AstValueFactory,
        scope: *mut DeclarationScope,
        body: *const ScopedList_Statement_ptr_void_ptr,
        expected_property_count: i32,
        parameter_count: i32,
        function_length: i32,
        function_syntax_kind: FunctionSyntaxKind,
        has_duplicate_parameters: FunctionLiteral_ParameterFlag,
        eager_compile_hint: FunctionLiteral_EagerCompileHint,
        position: i32,
        has_braces: bool,
        function_literal_id: i32,
        produced_preparse_data: *mut ProducedPreparseData,
    ) {
        *(this as *mut Expression) = Expression::new(position, AstNode::kFunctionLiteral);
        (*this).expected_property_count_ = expected_property_count;
        (*this).parameter_count_ = parameter_count;
        (*this).function_length_ = function_length;
        (*this).function_token_position_ = kNoSourcePosition;
        (*this).suspend_count_ = 0;
        (*this).function_literal_id_ = function_literal_id;
        (*this).raw_name_ = name;
        (*this).scope_ = scope;
        (*this).body_ = ZoneList_Statement_ptr::new_Vector_const_Statement_ptr(
            ScopedList_Statement_ptr_void_ptr::ToConstVector(body),
            zone,
        );
        (*this).raw_inferred_name_ = AstValueFactory::empty_cons_string(ast_value_factory);
        (*this).shared_function_info_ = Handle_SharedFunctionInfo::new();
        (*this).produced_preparse_data_ = produced_preparse_data;
        (*this).base.base.bit_field_ |= BitField_FunctionSyntaxKind_7_3::encode(function_syntax_kind)
            | BitField_bool_10_1::encode(has_duplicate_parameters == Self::kHasDuplicateParameters)
            | BitField_bool_11_1::encode(false)
            | BitField_bool_13_1::encode(has_braces)
            | BitField_bool_14_1::encode(false);
        if eager_compile_hint == Self::kShouldEagerCompile {
            Self::SetShouldEagerCompile(this);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutoAccessorInfo {
    pub generated_getter_: *mut FunctionLiteral,
    pub generated_setter_: *mut FunctionLiteral,
    // `accessor_storage_name_proxy_` is used to store the internal name of the
    // backing storage property associated with the generated getter/setters.
    pub accessor_storage_name_proxy_: *mut VariableProxy,
    // `property_private_name_proxy_` only has a value if the accessor keyword
    // was applied to a private field.
    pub property_private_name_proxy_: *mut VariableProxy,
}

impl AutoAccessorInfo {
    #[inline]
    pub unsafe fn generated_getter(this: *const Self) -> *mut FunctionLiteral { (*this).generated_getter_ }

    #[inline]
    pub unsafe fn generated_setter(this: *const Self) -> *mut FunctionLiteral { (*this).generated_setter_ }

    #[inline]
    pub unsafe fn accessor_storage_name_proxy(this: *const Self) -> *mut VariableProxy {
        (*this).accessor_storage_name_proxy_
    }

    #[inline]
    pub unsafe fn property_private_name_proxy(this: *const Self) -> *mut VariableProxy {
        (*this).property_private_name_proxy_
    }

    #[inline]
    pub unsafe fn set_property_private_name_proxy(this: *mut Self, property_private_name_proxy: *mut VariableProxy) {
        (*this).property_private_name_proxy_ = property_private_name_proxy;
    }

    #[inline]
    pub unsafe fn new(
        generated_getter: *mut FunctionLiteral,
        generated_setter: *mut FunctionLiteral,
        accessor_storage_name_proxy: *mut VariableProxy,
    ) -> Self {
        Self {
            generated_getter_: generated_getter,
            generated_setter_: generated_setter,
            accessor_storage_name_proxy_: accessor_storage_name_proxy,
            property_private_name_proxy_: std::ptr::null_mut::<VariableProxy>(),
        }
    }
}

// Property is used for passing information
// about a class literal's properties from the parser to the code generator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassLiteralProperty {
    pub base: LiteralProperty,
    pub kind_: ClassLiteralProperty_Kind,
    pub is_static_: bool,
    pub is_private_: bool,
    pub private_or_computed_name_proxy_: *mut VariableProxy,
}

impl ClassLiteralProperty {
    #[inline(always)]
    pub unsafe fn auto_accessor_info_(&self) -> *mut *mut AutoAccessorInfo {
        (&raw const *self as *mut u8).add(24) as *mut *mut AutoAccessorInfo
    }
}

pub type ClassLiteralProperty_Kind = u8;
impl ClassLiteralProperty {
    pub const METHOD: ClassLiteralProperty_Kind = 0;
    pub const GETTER: ClassLiteralProperty_Kind = 1;
    pub const SETTER: ClassLiteralProperty_Kind = 2;
    pub const FIELD: ClassLiteralProperty_Kind = 3;
    pub const AUTO_ACCESSOR: ClassLiteralProperty_Kind = 4;

    #[inline]
    pub unsafe fn kind(this: *const Self) -> ClassLiteralProperty_Kind { (*this).kind_ }

    #[inline]
    pub unsafe fn is_static(this: *const Self) -> bool { (*this).is_static_ }

    #[inline]
    pub unsafe fn is_private(this: *const Self) -> bool { (*this).is_private_ }

    #[inline]
    pub unsafe fn is_auto_accessor(this: *const Self) -> bool { Self::kind(this) == Self::AUTO_ACCESSOR }

    #[inline]
    pub unsafe fn set_computed_name_proxy(this: *mut Self, proxy: *mut VariableProxy) {
        (*this).private_or_computed_name_proxy_ = proxy;
    }

    #[inline]
    pub unsafe fn computed_name_var(this: *const Self) -> *mut Variable {
        VariableProxy::var((*this).private_or_computed_name_proxy_)
    }

    #[inline]
    pub unsafe fn SetPrivateNameProxy(this: *mut Self, proxy: *mut VariableProxy) {
        if Self::is_auto_accessor(this) {
            AutoAccessorInfo::set_property_private_name_proxy(Self::auto_accessor_info(this), proxy);
            return;
        }
        (*this).private_or_computed_name_proxy_ = proxy;
    }

    #[inline]
    pub unsafe fn private_name_var(this: *const Self) -> *mut Variable {
        VariableProxy::var((*this).private_or_computed_name_proxy_)
    }

    #[inline]
    pub unsafe fn auto_accessor_info(this: *mut Self) -> *mut AutoAccessorInfo { *(*this).auto_accessor_info_() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassLiteralStaticElement {
    pub kind_: ClassLiteralStaticElement_Kind,
    pub property_: *mut ClassLiteralProperty,
}

impl ClassLiteralStaticElement {
    #[inline(always)]
    pub unsafe fn static_block_(&self) -> *mut *mut Block { (&raw const *self as *mut u8).add(8) as *mut *mut Block }
}

pub type ClassLiteralStaticElement_Kind = u8;
impl ClassLiteralStaticElement {
    pub const PROPERTY: ClassLiteralStaticElement_Kind = 0;
    pub const STATIC_BLOCK: ClassLiteralStaticElement_Kind = 1;

    #[inline]
    pub unsafe fn kind(self) -> ClassLiteralStaticElement_Kind { self.kind_ }

    #[inline]
    pub unsafe fn property(self) -> *mut ClassLiteralProperty { self.property_ }

    #[inline]
    pub unsafe fn static_block(mut self) -> *mut Block { *self.static_block_() }

    #[inline]
    pub unsafe fn new_ClassLiteralProperty_ptr(property: *mut ClassLiteralProperty) -> Self {
        Self { kind_: Self::PROPERTY, property_: property }
    }

    #[inline]
    pub unsafe fn new(static_block: *mut Block) -> Self {
        let mut this = Self { kind_: Self::STATIC_BLOCK, property_: std::ptr::null_mut::<ClassLiteralProperty>() };
        *this.static_block_() = static_block;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeClassMembersStatement {
    pub base: Statement,
    pub fields_: *mut ZoneList_ClassLiteralProperty_ptr,
}

impl InitializeClassMembersStatement {
    #[inline]
    pub unsafe fn fields(self) -> *mut ZoneList_ClassLiteralProperty_ptr { self.fields_ }

    #[inline]
    pub unsafe fn new(fields: *mut ZoneList_ClassLiteralProperty_ptr, pos: i32) -> Self {
        Self { base: Statement::new(pos, AstNode::kInitializeClassMembersStatement), fields_: fields }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeClassStaticElementsStatement {
    pub base: Statement,
    pub elements_: *mut ZoneList_ClassLiteralStaticElement_ptr,
}

impl InitializeClassStaticElementsStatement {
    #[inline]
    pub unsafe fn elements(self) -> *mut ZoneList_ClassLiteralStaticElement_ptr { self.elements_ }

    #[inline]
    pub unsafe fn new(elements: *mut ZoneList_ClassLiteralStaticElement_ptr, pos: i32) -> Self {
        Self { base: Statement::new(pos, AstNode::kInitializeClassStaticElementsStatement), elements_: elements }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutoAccessorGetterBody {
    pub base: Statement,
    pub name_proxy_: *mut VariableProxy,
}

impl AutoAccessorGetterBody {
    #[inline]
    pub unsafe fn name_proxy(self) -> *mut VariableProxy { self.name_proxy_ }

    #[inline]
    pub unsafe fn new(name_proxy: *mut VariableProxy, pos: i32) -> Self {
        Self { base: Statement::new(pos, AstNode::kAutoAccessorGetterBody), name_proxy_: name_proxy }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutoAccessorSetterBody {
    pub base: Statement,
    pub name_proxy_: *mut VariableProxy,
}

impl AutoAccessorSetterBody {
    #[inline]
    pub unsafe fn name_proxy(self) -> *mut VariableProxy { self.name_proxy_ }

    #[inline]
    pub unsafe fn new(name_proxy: *mut VariableProxy, pos: i32) -> Self {
        Self { base: Statement::new(pos, AstNode::kAutoAccessorSetterBody), name_proxy_: name_proxy }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassLiteral {
    pub base: Expression,
    pub end_position_: i32,
    pub scope_: *mut ClassScope,
    pub extends_: *mut Expression,
    pub constructor_: *mut FunctionLiteral,
    pub public_members_: *mut ZoneList_ClassLiteralProperty_ptr,
    pub private_members_: *mut ZoneList_ClassLiteralProperty_ptr,
    pub static_initializer_: *mut FunctionLiteral,
    pub instance_members_initializer_function_: *mut FunctionLiteral,
    pub home_object_: *mut Variable,
    pub static_home_object_: *mut Variable,
}

impl ClassLiteral {
    #[inline]
    pub unsafe fn scope(this: *const Self) -> *mut ClassScope { (*this).scope_ }

    #[inline]
    pub unsafe fn extends(this: *const Self) -> *mut Expression { (*this).extends_ }

    #[inline]
    pub unsafe fn constructor(this: *const Self) -> *mut FunctionLiteral { (*this).constructor_ }

    #[inline]
    pub unsafe fn public_members(this: *const Self) -> *mut ZoneList_ClassLiteralProperty_ptr {
        (*this).public_members_
    }

    #[inline]
    pub unsafe fn private_members(this: *const Self) -> *mut ZoneList_ClassLiteralProperty_ptr {
        (*this).private_members_
    }

    #[inline]
    pub unsafe fn start_position(this: *const Self) -> i32 { (*this).base.base.position() }

    #[inline]
    pub unsafe fn end_position(this: *const Self) -> i32 { (*this).end_position_ }

    #[inline]
    pub unsafe fn is_anonymous_expression(this: *const Self) -> bool {
        BitField_bool_8_1::decode((*this).base.base.bit_field_)
    }

    #[inline]
    pub unsafe fn IsAnonymousFunctionDefinition(this: *const Self) -> bool { Self::is_anonymous_expression(this) }

    #[inline]
    pub unsafe fn static_initializer(this: *const Self) -> *mut FunctionLiteral { (*this).static_initializer_ }

    #[inline]
    pub unsafe fn instance_members_initializer_function(this: *const Self) -> *mut FunctionLiteral {
        (*this).instance_members_initializer_function_
    }

    #[inline]
    pub unsafe fn home_object(this: *const Self) -> *mut Variable { (*this).home_object_ }

    #[inline]
    pub unsafe fn static_home_object(this: *const Self) -> *mut Variable { (*this).static_home_object_ }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        scope: *mut ClassScope,
        extends: *mut Expression,
        constructor: *mut FunctionLiteral,
        public_members: *mut ZoneList_ClassLiteralProperty_ptr,
        private_members: *mut ZoneList_ClassLiteralProperty_ptr,
        static_initializer: *mut FunctionLiteral,
        instance_members_initializer_function: *mut FunctionLiteral,
        start_position: i32,
        end_position: i32,
        has_static_computed_names: bool,
        is_anonymous: bool,
        home_object: *mut Variable,
        static_home_object: *mut Variable,
    ) {
        *(this as *mut Expression) = Expression::new(start_position, AstNode::kClassLiteral);
        (*this).end_position_ = end_position;
        (*this).scope_ = scope;
        (*this).extends_ = extends;
        (*this).constructor_ = constructor;
        (*this).public_members_ = public_members;
        (*this).private_members_ = private_members;
        (*this).static_initializer_ = static_initializer;
        (*this).instance_members_initializer_function_ = instance_members_initializer_function;
        (*this).home_object_ = home_object;
        (*this).static_home_object_ = static_home_object;
        (*this).base.base.bit_field_ |=
            BitField_bool_7_1::encode(has_static_computed_names) | BitField_bool_8_1::encode(is_anonymous);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeFunctionLiteral {
    pub base: Expression,
    pub name_: *const AstRawString,
    pub extension_: *mut Extension,
}

impl NativeFunctionLiteral {
    #[inline]
    pub unsafe fn name(this: *const Self) -> DirectHandle_InternalizedString {
        DirectHandle_InternalizedString::new_InternalizedString(AstRawString::string((*this).name_))
    }

    #[inline]
    pub unsafe fn extension(this: *const Self) -> *mut Extension { (*this).extension_ }

    #[inline]
    pub unsafe fn new(name: *const AstRawString, extension: *mut Extension, pos: i32) -> Self {
        Self { base: Expression::new(pos, AstNode::kNativeFunctionLiteral), name_: name, extension_: extension }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuperPropertyReference {
    pub base: Expression,
    pub home_object_: *mut VariableProxy,
}

impl SuperPropertyReference {
    #[inline]
    pub unsafe fn home_object(self) -> *mut VariableProxy { self.home_object_ }

    #[inline]
    pub unsafe fn new(home_object: *mut VariableProxy, pos: i32) -> Self {
        Self { base: Expression::new(pos, AstNode::kSuperPropertyReference), home_object_: home_object }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuperCallReference {
    pub base: Expression,
    pub new_target_var_: *mut VariableProxy,
    pub this_function_var_: *mut VariableProxy,
}

impl SuperCallReference {
    #[inline]
    pub unsafe fn new_target_var(this: *const Self) -> *mut VariableProxy { (*this).new_target_var_ }

    #[inline]
    pub unsafe fn this_function_var(this: *const Self) -> *mut VariableProxy { (*this).this_function_var_ }

    // We take in ThisExpression* only as a proof that it was accessed.
    #[inline]
    pub unsafe fn new(new_target_var: *mut VariableProxy, this_function_var: *mut VariableProxy, pos: i32) -> Self {
        Self {
            base: Expression::new(pos, AstNode::kSuperCallReference),
            new_target_var_: new_target_var,
            this_function_var_: this_function_var,
        }
    }
}

// This AST Node is used to represent a dynamic import call --
// import(argument).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportCallExpression {
    pub base: Expression,
    pub specifier_: *mut Expression,
    pub phase_: ModuleImportPhase,
    pub import_options_: *mut Expression,
}

impl ImportCallExpression {
    #[inline]
    pub unsafe fn specifier(this: *const Self) -> *mut Expression { (*this).specifier_ }

    #[inline]
    pub unsafe fn phase(this: *const Self) -> ModuleImportPhase { (*this).phase_ }

    #[inline]
    pub unsafe fn import_options(this: *const Self) -> *mut Expression { (*this).import_options_ }

    #[inline]
    pub unsafe fn new(specifier: *mut Expression, phase: ModuleImportPhase, pos: i32) -> Self {
        Self {
            base: Expression::new(pos, AstNode::kImportCallExpression),
            specifier_: specifier,
            phase_: phase,
            import_options_: std::ptr::null_mut::<Expression>(),
        }
    }

    #[inline]
    pub unsafe fn new_Expression_ptr(
        specifier: *mut Expression,
        phase: ModuleImportPhase,
        import_options: *mut Expression,
        pos: i32,
    ) -> Self {
        Self {
            base: Expression::new(pos, AstNode::kImportCallExpression),
            specifier_: specifier,
            phase_: phase,
            import_options_: import_options,
        }
    }
}

// This class is produced when parsing the () in arrow functions without any
// arguments and is not actually a valid expression.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyParentheses {
    pub base: Expression,
}

impl EmptyParentheses {
    #[inline]
    pub unsafe fn new(pos: i32) -> Self {
        let mut this = Self { base: Expression::new(pos, AstNode::kEmptyParentheses) };
        Expression::mark_parenthesized(&raw mut this as *mut Expression);
        this
    }
}

// Represents the spec operation `GetTemplateObject(templateLiteral)`
// (defined at https://tc39.es/ecma262/#sec-gettemplateobject).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetTemplateObject {
    pub base: Expression,
    pub cooked_strings_: *const ZoneList_const_AstRawString_ptr,
    pub raw_strings_: *const ZoneList_const_AstRawString_ptr,
}

impl GetTemplateObject {
    #[inline]
    pub unsafe fn cooked_strings(this: *const Self) -> *const ZoneList_const_AstRawString_ptr {
        (*this).cooked_strings_
    }

    #[inline]
    pub unsafe fn raw_strings(this: *const Self) -> *const ZoneList_const_AstRawString_ptr { (*this).raw_strings_ }

    #[inline]
    pub unsafe fn new(
        cooked_strings: *const ZoneList_const_AstRawString_ptr,
        raw_strings: *const ZoneList_const_AstRawString_ptr,
        pos: i32,
    ) -> Self {
        Self {
            base: Expression::new(pos, AstNode::kGetTemplateObject),
            cooked_strings_: cooked_strings,
            raw_strings_: raw_strings,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateLiteral {
    pub base: Expression,
    pub string_parts_: *const ZoneList_const_AstRawString_ptr,
    pub substitutions_: *const ZoneList_Expression_ptr,
}

impl TemplateLiteral {
    #[inline]
    pub unsafe fn string_parts(this: *const Self) -> *const ZoneList_const_AstRawString_ptr { (*this).string_parts_ }

    #[inline]
    pub unsafe fn substitutions(this: *const Self) -> *const ZoneList_Expression_ptr { (*this).substitutions_ }

    #[inline]
    pub unsafe fn new(
        parts: *const ZoneList_const_AstRawString_ptr,
        substitutions: *const ZoneList_Expression_ptr,
        pos: i32,
    ) -> Self {
        Self {
            base: Expression::new(pos, AstNode::kTemplateLiteral),
            string_parts_: parts,
            substitutions_: substitutions,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstVisitor_AstFunctionLiteralIdReindexer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstVisitor_CallPrinter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstVisitor_Processor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstVisitor_SourceRangeAstVisitor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstVisitor_BytecodeGenerator {
    pub _empty: u8,
}

impl AstVisitor_AstFunctionLiteralIdReindexer {
    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut AstFunctionLiteralIdReindexer {
        this as *mut AstFunctionLiteralIdReindexer
    }
}

impl AstVisitor_CallPrinter {
    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut CallPrinter { this as *mut CallPrinter }
}

impl AstVisitor_Processor {
    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut Processor { this as *mut Processor }
}

impl AstVisitor_SourceRangeAstVisitor {
    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut SourceRangeAstVisitor { this as *mut SourceRangeAstVisitor }
}

impl AstVisitor_BytecodeGenerator {
    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut BytecodeGenerator { this as *mut BytecodeGenerator }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstNodeFactory {
    // This zone may be deallocated upon returning from parsing a function body
    // which we can guarantee is not going to be compiled or have its AST
    // inspected.
    // See ParseFunctionLiteral in parser.cc for preconditions.
    pub zone_: *mut Zone,
    pub ast_value_factory_: *mut AstValueFactory,
    pub empty_statement_: *mut EmptyStatement,
    pub this_expression_: *mut ThisExpression,
    pub failure_expression_: *mut FailureExpression,
}

impl AstNodeFactory {
    #[inline]
    pub unsafe fn new(ast_value_factory: *mut AstValueFactory, zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            ast_value_factory_: ast_value_factory,
            empty_statement_: Zone::New_EmptyStatement(zone),
            this_expression_: Zone::internal_New_ThisExpression_i32_ref_i32_ref_102_49f5e(zone, kNoSourcePosition_.p()),
            failure_expression_: Zone::New_FailureExpression(zone),
        }
    }

    #[inline]
    pub unsafe fn ast_node_factory(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn ast_value_factory(this: *const Self) -> *mut AstValueFactory { (*this).ast_value_factory_ }

    #[inline]
    pub unsafe fn NewVariableDeclaration(this: *mut Self, mut pos: i32) -> *mut VariableDeclaration {
        Zone::New_VariableDeclaration_i32_ref((*this).zone_, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewNestedVariableDeclaration(
        this: *mut Self,
        mut scope: *mut Scope,
        mut pos: i32,
    ) -> *mut NestedVariableDeclaration {
        Zone::New_a0e7((*this).zone_, &raw mut scope, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewFunctionDeclaration(
        this: *mut Self,
        mut fun: *mut FunctionLiteral,
        mut pos: i32,
    ) -> *mut FunctionDeclaration {
        Zone::New_72ac((*this).zone_, &raw mut fun, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewBlock(this: *mut Self, mut capacity: i32, mut ignore_completion_value: bool) -> *mut Block {
        Zone::New_Block_9a72(
            (*this).zone_,
            &raw mut (*this).zone_,
            &raw mut capacity,
            &raw mut ignore_completion_value,
            &mut false,
            &mut false,
        )
    }

    #[inline]
    pub unsafe fn NewBlock_bool_bool(
        this: *mut Self,
        mut ignore_completion_value: bool,
        mut is_breakable: bool,
    ) -> *mut Block {
        Zone::New_Block_bool_ref_bool_ref_bool(
            (*this).zone_,
            &raw mut ignore_completion_value,
            &raw mut is_breakable,
            &mut false,
        )
    }

    #[inline]
    pub unsafe fn NewBlock_bool_ScopedList_Statement_ptr_void_ptr_ref(
        this: *mut Self,
        ignore_completion_value: bool,
        statements: *const ScopedList_Statement_ptr_void_ptr,
    ) -> *mut Block {
        let result = Self::NewBlock_bool_bool(this, ignore_completion_value, false);
        Block::InitializeStatements(result, statements, (*this).zone_);
        result
    }

    #[inline]
    pub unsafe fn NewParameterInitializationBlock(
        this: *mut Self,
        statements: *const ScopedList_Statement_ptr_void_ptr,
    ) -> *mut Block {
        let result = Zone::New_Block_bool_bool_bool((*this).zone_, &mut true, &mut false, &mut true);
        Block::InitializeStatements(result, statements, (*this).zone_);
        result
    }

    #[inline]
    pub unsafe fn NewDoWhileStatement(this: *mut Self, mut pos: i32) -> *mut DoWhileStatement {
        Zone::New_DoWhileStatement_i32_ref((*this).zone_, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewWhileStatement(this: *mut Self, mut pos: i32) -> *mut WhileStatement {
        Zone::New_WhileStatement_i32_ref((*this).zone_, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewForStatement(this: *mut Self, mut pos: i32) -> *mut ForStatement {
        Zone::New_ForStatement_i32_ref((*this).zone_, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewSwitchStatement(this: *mut Self, mut tag: *mut Expression, mut pos: i32) -> *mut SwitchStatement {
        Zone::New_SwitchStatement_493a((*this).zone_, &raw mut (*this).zone_, &raw mut tag, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewForEachStatement(
        this: *mut Self,
        visit_mode: ForEachStatement_VisitMode,
        mut pos: i32,
    ) -> *mut ForEachStatement {
        match visit_mode {
            ForEachStatement::ENUMERATE => {
                return Zone::New_ForInStatement_i32_ref((*this).zone_, &raw mut pos) as *mut ForEachStatement;
            }
            ForEachStatement::ITERATE => {
                return Zone::New_ForOfStatement_cc69((*this).zone_, &raw mut pos, &mut iterator_type::kNormal)
                    as *mut ForEachStatement;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn NewForOfStatement(this: *mut Self, mut pos: i32, mut type_: IteratorType) -> *mut ForOfStatement {
        Zone::New_ForOfStatement_5e30((*this).zone_, &raw mut pos, &raw mut type_)
    }

    #[inline]
    pub unsafe fn NewExpressionStatement(
        this: *mut Self,
        mut expression: *mut Expression,
        mut pos: i32,
    ) -> *mut ExpressionStatement {
        Zone::New_863f((*this).zone_, &raw mut expression, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewContinueStatement(
        this: *mut Self,
        mut target: *mut IterationStatement,
        mut pos: i32,
    ) -> *mut ContinueStatement {
        Zone::New_ade5((*this).zone_, &raw mut target, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewBreakStatement(
        this: *mut Self,
        mut target: *mut BreakableStatement,
        mut pos: i32,
    ) -> *mut BreakStatement {
        Zone::New_BreakStatement_2cdb((*this).zone_, &raw mut target, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewReturnStatement(
        this: *mut Self,
        mut expression: *mut Expression,
        mut pos: i32,
        mut end_position: i32,
    ) -> *mut ReturnStatement {
        Zone::New_ReturnStatement_eb61(
            (*this).zone_,
            &raw mut expression,
            &mut ReturnStatement::kNormal,
            &raw mut pos,
            &raw mut end_position,
        )
    }

    #[inline]
    pub unsafe fn NewAsyncReturnStatement(
        this: *mut Self,
        mut expression: *mut Expression,
        mut pos: i32,
        mut end_position: i32,
    ) -> *mut ReturnStatement {
        Zone::New_ReturnStatement_eb61(
            (*this).zone_,
            &raw mut expression,
            &mut ReturnStatement::kAsyncReturn,
            &raw mut pos,
            &raw mut end_position,
        )
    }

    #[inline]
    pub unsafe fn NewWithStatement(
        this: *mut Self,
        mut scope: *mut Scope,
        mut expression: *mut Expression,
        mut statement: *mut Statement,
        mut pos: i32,
    ) -> *mut WithStatement {
        Zone::New_WithStatement_1e2a(
            (*this).zone_,
            &raw mut scope,
            &raw mut expression,
            &raw mut statement,
            &raw mut pos,
        )
    }

    #[inline]
    pub unsafe fn NewIfStatement(
        this: *mut Self,
        mut condition: *mut Expression,
        mut then_statement: *mut Statement,
        mut else_statement: *mut Statement,
        mut pos: i32,
    ) -> *mut IfStatement {
        Zone::New_IfStatement_2e87(
            (*this).zone_,
            &raw mut condition,
            &raw mut then_statement,
            &raw mut else_statement,
            &raw mut pos,
        )
    }

    #[inline]
    pub unsafe fn NewTryCatchStatement(
        this: *mut Self,
        mut try_block: *mut Block,
        mut scope: *mut Scope,
        mut catch_block: *mut Block,
        mut pos: i32,
    ) -> *mut TryCatchStatement {
        Zone::New_716e(
            (*this).zone_,
            &raw mut try_block,
            &raw mut scope,
            &raw mut catch_block,
            &mut HandlerTable::CAUGHT,
            &raw mut pos,
        )
    }

    #[inline]
    pub unsafe fn NewTryFinallyStatement(
        this: *mut Self,
        mut try_block: *mut Block,
        mut finally_block: *mut Block,
        mut pos: i32,
    ) -> *mut TryFinallyStatement {
        Zone::New_710e((*this).zone_, &raw mut try_block, &raw mut finally_block, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewDebuggerStatement(this: *mut Self, mut pos: i32) -> *mut DebuggerStatement {
        Zone::New_DebuggerStatement_i32_ref((*this).zone_, &raw mut pos)
    }

    #[inline]
    pub unsafe fn EmptyStatement(this: *mut Self) -> *mut EmptyStatement { (*this).empty_statement_ }

    #[inline]
    pub unsafe fn ThisExpression(this: *mut Self) -> *mut ThisExpression {
        // Clear any previously set "parenthesized" flag on this_expression_ so this
        // particular token does not inherit the it. The flag is used to check
        // during arrow function head parsing whether we came from parenthesized
        // exprssion parsing, since additional arrow function verification was done
        // there. It does not matter whether a flag is unset after arrow head
        // verification, so clearing at this point is fine.
        Expression::clear_parenthesized((*this).this_expression_ as *mut Expression);
        (*this).this_expression_
    }

    #[inline]
    pub unsafe fn NewThisExpression(this: *mut Self, mut pos: i32) -> *mut ThisExpression {
        Zone::internal_New_ThisExpression_i32_ref_i32_ref_102_4c46c((*this).zone_, &raw mut pos)
    }

    #[inline]
    pub unsafe fn FailureExpression(this: *mut Self) -> *mut FailureExpression { (*this).failure_expression_ }

    #[inline]
    pub unsafe fn NewSloppyBlockFunctionStatement(
        this: *mut Self,
        mut pos: i32,
        mut var: *mut Variable,
        mut init: Token_Value,
    ) -> *mut SloppyBlockFunctionStatement {
        Zone::New_e703((*this).zone_, &raw mut pos, &raw mut var, &raw mut init, &mut Self::EmptyStatement(this))
    }

    #[inline]
    pub unsafe fn NewCaseClause(
        this: *mut Self,
        mut label: *mut Expression,
        statements: *const ScopedList_Statement_ptr_void_ptr,
    ) -> *mut CaseClause {
        Zone::New_CaseClause_d95e((*this).zone_, &raw mut (*this).zone_, &raw mut label, statements)
    }

    #[inline]
    pub unsafe fn NewStringLiteral(this: *mut Self, mut string: *const AstRawString, mut pos: i32) -> *mut Literal {
        Zone::New_Literal_a385((*this).zone_, &raw mut string, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewConsStringLiteral(this: *mut Self, mut string: *mut AstConsString, mut pos: i32) -> *mut Literal {
        Zone::New_Literal_deb4((*this).zone_, &raw mut string, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewSmiLiteral(this: *mut Self, mut number: i32, mut pos: i32) -> *mut Literal {
        Zone::New_Literal_i32_ref_i32_ref((*this).zone_, &raw mut number, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewBigIntLiteral(this: *mut Self, mut bigint: AstBigInt, mut pos: i32) -> *mut Literal {
        Zone::New_Literal_AstBigInt_ref_i32_ref((*this).zone_, &raw mut bigint, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewBooleanLiteral(this: *mut Self, mut b: bool, mut pos: i32) -> *mut Literal {
        Zone::New_Literal_bool_ref_i32_ref((*this).zone_, &raw mut b, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewNullLiteral(this: *mut Self, mut pos: i32) -> *mut Literal {
        Zone::internal_New_Literal_Type_i32_ref_Type_ref_i32_ref_102_78746(
            (*this).zone_,
            &mut Literal::kNull,
            &raw mut pos,
        )
    }

    #[inline]
    pub unsafe fn NewUndefinedLiteral(this: *mut Self, mut pos: i32) -> *mut Literal {
        Zone::internal_New_Literal_Type_i32_ref_Type_ref_i32_ref_102_78746(
            (*this).zone_,
            &mut Literal::kUndefined,
            &raw mut pos,
        )
    }

    #[inline]
    pub unsafe fn NewTheHoleLiteral(this: *mut Self) -> *mut Literal {
        Zone::internal_New_Literal_Type_i32_ref_Type_ref_i32_ref_102_4920b(
            (*this).zone_,
            &mut Literal::kTheHole,
            kNoSourcePosition_.p(),
        )
    }

    #[inline]
    pub unsafe fn NewObjectLiteral(
        this: *mut Self,
        properties: *const ScopedList_6af2,
        mut boilerplate_properties: u32,
        mut pos: i32,
        mut has_rest_property: bool,
        mut home_object: *mut Variable,
    ) -> *mut ObjectLiteral {
        Zone::New_ObjectLiteral_c20b(
            (*this).zone_,
            &raw mut (*this).zone_,
            properties,
            &raw mut boilerplate_properties,
            &raw mut pos,
            &raw mut has_rest_property,
            &raw mut home_object,
        )
    }

    #[inline]
    pub unsafe fn NewObjectLiteralProperty_Kind(
        this: *mut Self,
        mut key: *mut Expression,
        mut value: *mut Expression,
        mut kind: ObjectLiteralProperty_Kind,
        mut is_computed_name: bool,
    ) -> *mut ObjectLiteralProperty {
        Zone::New_8968((*this).zone_, &raw mut key, &raw mut value, &raw mut kind, &raw mut is_computed_name)
    }

    #[inline]
    pub unsafe fn NewObjectLiteralProperty(
        this: *mut Self,
        mut key: *mut Expression,
        mut value: *mut Expression,
        mut is_computed_name: bool,
    ) -> *mut ObjectLiteralProperty {
        Zone::New_2aab(
            (*this).zone_,
            &raw mut (*this).ast_value_factory_,
            &raw mut key,
            &raw mut value,
            &raw mut is_computed_name,
        )
    }

    #[inline]
    pub unsafe fn NewRegExpLiteral(
        this: *mut Self,
        mut pattern: *const AstRawString,
        mut flags: i32,
        mut pos: i32,
    ) -> *mut RegExpLiteral {
        Zone::New_RegExpLiteral_e584((*this).zone_, &raw mut pattern, &raw mut flags, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewArrayLiteral(
        this: *mut Self,
        values: *const ScopedList_Expression_ptr_void_ptr,
        mut first_spread_index: i32,
        mut pos: i32,
    ) -> *mut ArrayLiteral {
        Zone::New_ArrayLiteral_80c0(
            (*this).zone_,
            &raw mut (*this).zone_,
            values,
            &raw mut first_spread_index,
            &raw mut pos,
        )
    }

    #[inline]
    pub unsafe fn NewVariableProxy(
        this: *mut Self,
        mut var: *mut Variable,
        mut start_position: i32,
    ) -> *mut VariableProxy {
        Zone::New_VariableProxy_10a3((*this).zone_, &raw mut var, &raw mut start_position)
    }

    #[inline]
    pub unsafe fn NewVariableProxy_AstRawString_ptr(
        this: *mut Self,
        mut name: *const AstRawString,
        mut variable_kind: VariableKind,
        mut start_position: i32,
    ) -> *mut VariableProxy {
        Zone::New_VariableProxy_dd33((*this).zone_, &raw mut name, &raw mut variable_kind, &raw mut start_position)
    }

    // Recreates the VariableProxy in this Zone.
    #[inline]
    pub unsafe fn CopyVariableProxy(this: *mut Self, mut proxy: *mut VariableProxy) -> *mut VariableProxy {
        Zone::New_VariableProxy_4fdc((*this).zone_, &raw mut proxy)
    }

    #[inline]
    pub unsafe fn CopyVariable(this: *mut Self, mut variable: *mut Variable) -> *mut Variable {
        Zone::New_Variable_Variable_ptr_ref((*this).zone_, &raw mut variable)
    }

    #[inline]
    pub unsafe fn NewOptionalChain(this: *mut Self, mut expression: *mut Expression) -> *mut OptionalChain {
        Zone::New_OptionalChain_Expression_ptr_ref((*this).zone_, &raw mut expression)
    }

    #[inline]
    pub unsafe fn NewProperty(
        this: *mut Self,
        mut obj: *mut Expression,
        mut key: *mut Expression,
        mut pos: i32,
        mut optional_chain: bool,
    ) -> *mut Property {
        Zone::New_Property_ca69((*this).zone_, &raw mut obj, &raw mut key, &raw mut pos, &raw mut optional_chain)
    }

    #[inline]
    pub unsafe fn NewCall(
        this: *mut Self,
        mut expression: *mut Expression,
        arguments: *const ScopedList_Expression_ptr_void_ptr,
        mut pos: i32,
        mut has_spread: bool,
        mut eval_scope_info_index: i32,
        mut optional_chain: bool,
    ) -> *mut Call {
        Zone::New_Call_d84d(
            (*this).zone_,
            &raw mut (*this).zone_,
            &raw mut expression,
            arguments,
            &raw mut pos,
            &raw mut has_spread,
            &raw mut eval_scope_info_index,
            &raw mut optional_chain,
        )
    }

    #[inline]
    pub unsafe fn NewSuperCallForwardArgs(
        this: *mut Self,
        mut expression: *mut SuperCallReference,
        mut pos: i32,
    ) -> *mut SuperCallForwardArgs {
        Zone::New_da44((*this).zone_, &raw mut (*this).zone_, &raw mut expression, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewTaggedTemplate(
        this: *mut Self,
        mut expression: *mut Expression,
        arguments: *const ScopedList_Expression_ptr_void_ptr,
        mut pos: i32,
    ) -> *mut Call {
        Zone::New_Call_62b0(
            (*this).zone_,
            &raw mut (*this).zone_,
            &raw mut expression,
            arguments,
            &raw mut pos,
            &mut call_tagged_template_tag::kTrue,
        )
    }

    #[inline]
    pub unsafe fn NewCallNew(
        this: *mut Self,
        mut expression: *mut Expression,
        arguments: *const ScopedList_Expression_ptr_void_ptr,
        mut pos: i32,
        mut has_spread: bool,
    ) -> *mut CallNew {
        Zone::New_CallNew_cb0a(
            (*this).zone_,
            &raw mut (*this).zone_,
            &raw mut expression,
            arguments,
            &raw mut pos,
            &raw mut has_spread,
        )
    }

    #[inline]
    pub unsafe fn NewCallRuntime(
        this: *mut Self,
        id: Runtime_FunctionId,
        arguments: *const ScopedList_Expression_ptr_void_ptr,
        mut pos: i32,
    ) -> *mut CallRuntime {
        Zone::New_CallRuntime_5466(
            (*this).zone_,
            &raw mut (*this).zone_,
            &mut Runtime::FunctionForId(id),
            arguments,
            &raw mut pos,
        )
    }

    #[inline]
    pub unsafe fn NewCallRuntime_Function_ptr(
        this: *mut Self,
        mut function: *const Runtime_Function,
        arguments: *const ScopedList_Expression_ptr_void_ptr,
        mut pos: i32,
    ) -> *mut CallRuntime {
        Zone::New_CallRuntime_5237((*this).zone_, &raw mut (*this).zone_, &raw mut function, arguments, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewUnaryOperation(
        this: *mut Self,
        mut op: Token_Value,
        mut expression: *mut Expression,
        mut pos: i32,
    ) -> *mut UnaryOperation {
        Zone::New_UnaryOperation_efaf((*this).zone_, &raw mut op, &raw mut expression, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewBinaryOperation(
        this: *mut Self,
        mut op: Token_Value,
        mut left: *mut Expression,
        mut right: *mut Expression,
        mut pos: i32,
    ) -> *mut BinaryOperation {
        Zone::New_BinaryOperation_cdd8((*this).zone_, &raw mut op, &raw mut left, &raw mut right, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewNaryOperation(
        this: *mut Self,
        mut op: Token_Value,
        mut first: *mut Expression,
        mut initial_subsequent_size: usize,
    ) -> *mut NaryOperation {
        Zone::New_NaryOperation_707f(
            (*this).zone_,
            &raw mut (*this).zone_,
            &raw mut op,
            &raw mut first,
            &raw mut initial_subsequent_size,
        )
    }

    #[inline]
    pub unsafe fn NewCountOperation(
        this: *mut Self,
        mut op: Token_Value,
        mut is_prefix: bool,
        mut expr: *mut Expression,
        mut pos: i32,
    ) -> *mut CountOperation {
        Zone::New_CountOperation_df2a((*this).zone_, &raw mut op, &raw mut is_prefix, &raw mut expr, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewCompareOperation(
        this: *mut Self,
        mut op: Token_Value,
        mut left: *mut Expression,
        mut right: *mut Expression,
        mut pos: i32,
    ) -> *mut CompareOperation {
        Zone::New_CompareOperation_670f((*this).zone_, &raw mut op, &raw mut left, &raw mut right, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewSpread(
        this: *mut Self,
        mut expression: *mut Expression,
        mut pos: i32,
        mut expr_pos: i32,
    ) -> *mut Spread {
        Zone::New_Spread_4aed((*this).zone_, &raw mut expression, &raw mut pos, &raw mut expr_pos)
    }

    #[inline]
    pub unsafe fn NewConditionalChain(this: *mut Self, mut initial_size: usize, mut pos: i32) -> *mut ConditionalChain {
        Zone::New_ConditionalChain_4aa1((*this).zone_, &raw mut (*this).zone_, &raw mut initial_size, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewConditional(
        this: *mut Self,
        mut condition: *mut Expression,
        mut then_expression: *mut Expression,
        mut else_expression: *mut Expression,
        mut position: i32,
    ) -> *mut Conditional {
        Zone::New_Conditional_f56c(
            (*this).zone_,
            &raw mut condition,
            &raw mut then_expression,
            &raw mut else_expression,
            &raw mut position,
        )
    }

    #[inline]
    pub unsafe fn NewAssignment(
        this: *mut Self,
        mut op: Token_Value,
        mut target: *mut Expression,
        mut value: *mut Expression,
        mut pos: i32,
    ) -> *mut Assignment {
        if op == Token::kAssign || op == Token::kInit {
            Zone::New_Assignment_0c84(
                (*this).zone_,
                &mut AstNode::kAssignment,
                &raw mut op,
                &raw mut target,
                &raw mut value,
                &raw mut pos,
            )
        } else {
            Zone::New_8af4(
                (*this).zone_,
                &raw mut op,
                &raw mut target,
                &raw mut value,
                &raw mut pos,
                &mut Self::NewBinaryOperation(
                    this,
                    Token::BinaryOpForAssignment(op),
                    target,
                    value,
                    pos.wrapping_add(1),
                ),
            ) as *mut Assignment
        }
    }

    #[inline]
    pub unsafe fn NewYield(
        this: *mut Self,
        mut expression: *mut Expression,
        mut pos: i32,
        mut on_abrupt_resume: Suspend_OnAbruptResume,
    ) -> *mut Suspend {
        if expression.is_null() {
            expression = Self::NewUndefinedLiteral(this, pos) as *mut Expression;
        }
        Zone::New_Yield_6188((*this).zone_, &raw mut expression, &raw mut pos, &raw mut on_abrupt_resume)
            as *mut Suspend
    }

    #[inline]
    pub unsafe fn NewYieldStar(this: *mut Self, mut expression: *mut Expression, mut pos: i32) -> *mut YieldStar {
        Zone::New_YieldStar_c790((*this).zone_, &raw mut expression, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewAwait(this: *mut Self, mut expression: *mut Expression, mut pos: i32) -> *mut Await {
        if expression.is_null() {
            expression = Self::NewUndefinedLiteral(this, pos) as *mut Expression;
        }
        Zone::New_Await_Expression_ptr_ref_i32_ref((*this).zone_, &raw mut expression, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewThrow(this: *mut Self, mut exception: *mut Expression, mut pos: i32) -> *mut Throw {
        Zone::New_Throw_Expression_ptr_ref_i32_ref((*this).zone_, &raw mut exception, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewFunctionLiteral(
        this: *mut Self,
        name: *const AstRawString,
        mut scope: *mut DeclarationScope,
        body: *const ScopedList_Statement_ptr_void_ptr,
        mut expected_property_count: i32,
        mut parameter_count: i32,
        mut function_length: i32,
        mut has_duplicate_parameters: FunctionLiteral_ParameterFlag,
        mut function_syntax_kind: FunctionSyntaxKind,
        mut eager_compile_hint: FunctionLiteral_EagerCompileHint,
        mut position: i32,
        mut has_braces: bool,
        mut function_literal_id: i32,
        mut produced_preparse_data: *mut ProducedPreparseData,
    ) -> *mut FunctionLiteral {
        Zone::New_FunctionLiteral_25fa(
            (*this).zone_,
            &raw mut (*this).zone_,
            &mut if !name.is_null() {
                AstValueFactory::NewConsString_AstRawString_ptr((*this).ast_value_factory_, name)
            } else {
                std::ptr::null_mut::<AstConsString>()
            },
            &raw mut (*this).ast_value_factory_,
            &raw mut scope,
            body,
            &raw mut expected_property_count,
            &raw mut parameter_count,
            &raw mut function_length,
            &raw mut function_syntax_kind,
            &raw mut has_duplicate_parameters,
            &raw mut eager_compile_hint,
            &raw mut position,
            &raw mut has_braces,
            &raw mut function_literal_id,
            &raw mut produced_preparse_data,
        )
    }

    // Creates a FunctionLiteral representing a top-level script, the
    // result of an eval (top-level or otherwise), or the result of calling
    // the Function constructor.
    #[inline]
    pub unsafe fn NewScriptOrEvalFunctionLiteral(
        this: *mut Self,
        mut scope: *mut DeclarationScope,
        body: *const ScopedList_Statement_ptr_void_ptr,
        mut expected_property_count: i32,
        mut parameter_count: i32,
    ) -> *mut FunctionLiteral {
        Zone::New_FunctionLiteral_d140(
            (*this).zone_,
            &raw mut (*this).zone_,
            &mut AstValueFactory::empty_cons_string((*this).ast_value_factory_),
            &raw mut (*this).ast_value_factory_,
            &raw mut scope,
            body,
            &raw mut expected_property_count,
            &raw mut parameter_count,
            &raw mut parameter_count,
            &mut function_syntax_kind::kAnonymousExpression,
            &mut FunctionLiteral::kNoDuplicateParameters,
            &mut FunctionLiteral::kShouldLazyCompile,
            &mut 0,
            &mut false,
            kFunctionLiteralIdTopLevel_.p(),
        )
    }

    #[inline]
    pub unsafe fn NewAutoAccessorInfo(
        this: *mut Self,
        mut generated_getter: *mut FunctionLiteral,
        mut generated_setter: *mut FunctionLiteral,
        mut accessor_storage_name_proxy: *mut VariableProxy,
    ) -> *mut AutoAccessorInfo {
        Zone::New_AutoAccessorInfo_9aa4(
            (*this).zone_,
            &raw mut generated_getter,
            &raw mut generated_setter,
            &raw mut accessor_storage_name_proxy,
        )
    }

    #[inline]
    pub unsafe fn NewClassLiteralProperty(
        this: *mut Self,
        mut key: *mut Expression,
        mut value: *mut Expression,
        mut kind: ClassLiteralProperty_Kind,
        mut is_static: bool,
        mut is_computed_name: bool,
        mut is_private: bool,
    ) -> *mut ClassLiteralProperty {
        Zone::New_e6a8(
            (*this).zone_,
            &raw mut key,
            &raw mut value,
            &raw mut kind,
            &raw mut is_static,
            &raw mut is_computed_name,
            &raw mut is_private,
        )
    }

    #[inline]
    pub unsafe fn NewClassLiteralProperty_AutoAccessorInfo_ptr(
        this: *mut Self,
        mut key: *mut Expression,
        mut value: *mut Expression,
        mut auto_accessor_info: *mut AutoAccessorInfo,
        mut is_static: bool,
        mut is_computed_name: bool,
        mut is_private: bool,
    ) -> *mut ClassLiteralProperty {
        Zone::New_707f(
            (*this).zone_,
            &raw mut key,
            &raw mut value,
            &raw mut auto_accessor_info,
            &raw mut is_static,
            &raw mut is_computed_name,
            &raw mut is_private,
        )
    }

    #[inline]
    pub unsafe fn NewClassLiteralStaticElement_ClassLiteralProperty_ptr(
        this: *mut Self,
        mut property: *mut ClassLiteralProperty,
    ) -> *mut ClassLiteralStaticElement {
        Zone::New_0824((*this).zone_, &raw mut property)
    }

    #[inline]
    pub unsafe fn NewClassLiteralStaticElement(
        this: *mut Self,
        mut static_block: *mut Block,
    ) -> *mut ClassLiteralStaticElement {
        Zone::New_7a7d((*this).zone_, &raw mut static_block)
    }

    #[inline]
    pub unsafe fn NewClassLiteral(
        this: *mut Self,
        mut scope: *mut ClassScope,
        mut extends: *mut Expression,
        mut constructor: *mut FunctionLiteral,
        mut public_members: *mut ZoneList_ClassLiteralProperty_ptr,
        mut private_members: *mut ZoneList_ClassLiteralProperty_ptr,
        mut static_initializer: *mut FunctionLiteral,
        mut instance_members_initializer_function: *mut FunctionLiteral,
        mut start_position: i32,
        mut end_position: i32,
        mut has_static_computed_names: bool,
        mut is_anonymous: bool,
        mut home_object: *mut Variable,
        mut static_home_object: *mut Variable,
    ) -> *mut ClassLiteral {
        Zone::New_ClassLiteral_850f(
            (*this).zone_,
            &raw mut scope,
            &raw mut extends,
            &raw mut constructor,
            &raw mut public_members,
            &raw mut private_members,
            &raw mut static_initializer,
            &raw mut instance_members_initializer_function,
            &raw mut start_position,
            &raw mut end_position,
            &raw mut has_static_computed_names,
            &raw mut is_anonymous,
            &raw mut home_object,
            &raw mut static_home_object,
        )
    }

    #[inline]
    pub unsafe fn NewNativeFunctionLiteral(
        this: *mut Self,
        mut name: *const AstRawString,
        mut extension: *mut Extension,
        mut pos: i32,
    ) -> *mut NativeFunctionLiteral {
        Zone::New_24ad((*this).zone_, &raw mut name, &raw mut extension, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewSuperPropertyReference(
        this: *mut Self,
        mut home_object_var: *mut VariableProxy,
        mut pos: i32,
    ) -> *mut SuperPropertyReference {
        Zone::New_c31b((*this).zone_, &raw mut home_object_var, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewSuperCallReference(
        this: *mut Self,
        mut new_target_var: *mut VariableProxy,
        mut this_function_var: *mut VariableProxy,
        mut pos: i32,
    ) -> *mut SuperCallReference {
        Zone::New_1473((*this).zone_, &raw mut new_target_var, &raw mut this_function_var, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewEmptyParentheses(this: *mut Self, mut pos: i32) -> *mut EmptyParentheses {
        Zone::New_EmptyParentheses_i32_ref((*this).zone_, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewGetTemplateObject(
        this: *mut Self,
        mut cooked_strings: *const ZoneList_const_AstRawString_ptr,
        mut raw_strings: *const ZoneList_const_AstRawString_ptr,
        mut pos: i32,
    ) -> *mut GetTemplateObject {
        Zone::New_d862((*this).zone_, &raw mut cooked_strings, &raw mut raw_strings, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewTemplateLiteral(
        this: *mut Self,
        mut string_parts: *const ZoneList_const_AstRawString_ptr,
        mut substitutions: *const ZoneList_Expression_ptr,
        mut pos: i32,
    ) -> *mut TemplateLiteral {
        Zone::New_TemplateLiteral_decd((*this).zone_, &raw mut string_parts, &raw mut substitutions, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewImportCallExpression(
        this: *mut Self,
        mut specifier: *mut Expression,
        mut phase: ModuleImportPhase,
        mut pos: i32,
    ) -> *mut ImportCallExpression {
        Zone::New_69c2((*this).zone_, &raw mut specifier, &raw mut phase, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewImportCallExpression_Expression_ptr(
        this: *mut Self,
        mut specifier: *mut Expression,
        mut phase: ModuleImportPhase,
        mut import_options: *mut Expression,
        mut pos: i32,
    ) -> *mut ImportCallExpression {
        Zone::New_137e((*this).zone_, &raw mut specifier, &raw mut phase, &raw mut import_options, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewInitializeClassMembersStatement(
        this: *mut Self,
        mut args: *mut ZoneList_ClassLiteralProperty_ptr,
        mut pos: i32,
    ) -> *mut InitializeClassMembersStatement {
        Zone::New_dbaa((*this).zone_, &raw mut args, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewInitializeClassStaticElementsStatement(
        this: *mut Self,
        mut args: *mut ZoneList_ClassLiteralStaticElement_ptr,
        mut pos: i32,
    ) -> *mut InitializeClassStaticElementsStatement {
        Zone::New_c6a4((*this).zone_, &raw mut args, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewAutoAccessorGetterBody(
        this: *mut Self,
        mut name_proxy: *mut VariableProxy,
        mut pos: i32,
    ) -> *mut AutoAccessorGetterBody {
        Zone::New_d088((*this).zone_, &raw mut name_proxy, &raw mut pos)
    }

    #[inline]
    pub unsafe fn NewAutoAccessorSetterBody(
        this: *mut Self,
        mut name_proxy: *mut VariableProxy,
        mut pos: i32,
    ) -> *mut AutoAccessorSetterBody {
        Zone::New_d24c((*this).zone_, &raw mut name_proxy, &raw mut pos)
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }
}

impl AstNode {
    #[inline(always)]
    pub unsafe fn AsArrayLiteral_const(this: *const Self) -> *const ArrayLiteral {
        if (*this).node_type() == Self::kArrayLiteral {
            this as *const ArrayLiteral
        } else {
            std::ptr::null::<ArrayLiteral>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsArrayLiteral(this: *mut Self) -> *mut ArrayLiteral {
        if (*this).node_type() == Self::kArrayLiteral {
            this as *mut ArrayLiteral
        } else {
            std::ptr::null_mut::<ArrayLiteral>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsAssignment(this: *mut Self) -> *mut Assignment {
        if (*this).node_type() == Self::kAssignment {
            this as *mut Assignment
        } else {
            std::ptr::null_mut::<Assignment>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsBinaryOperation(this: *mut Self) -> *mut BinaryOperation {
        if (*this).node_type() == Self::kBinaryOperation {
            this as *mut BinaryOperation
        } else {
            std::ptr::null_mut::<BinaryOperation>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsBlock(this: *mut Self) -> *mut Block {
        if (*this).node_type() == Self::kBlock { this as *mut Block } else { std::ptr::null_mut::<Block>() }
    }

    #[inline(always)]
    pub unsafe fn AsCall(this: *mut Self) -> *mut Call {
        if (*this).node_type() == Self::kCall { this as *mut Call } else { std::ptr::null_mut::<Call>() }
    }

    #[inline(always)]
    pub unsafe fn AsClassLiteral_const(this: *const Self) -> *const ClassLiteral {
        if (*this).node_type() == Self::kClassLiteral {
            this as *const ClassLiteral
        } else {
            std::ptr::null::<ClassLiteral>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsClassLiteral(this: *mut Self) -> *mut ClassLiteral {
        if (*this).node_type() == Self::kClassLiteral {
            this as *mut ClassLiteral
        } else {
            std::ptr::null_mut::<ClassLiteral>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsConditional(this: *mut Self) -> *mut Conditional {
        if (*this).node_type() == Self::kConditional {
            this as *mut Conditional
        } else {
            std::ptr::null_mut::<Conditional>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsConditionalChain(this: *mut Self) -> *mut ConditionalChain {
        if (*this).node_type() == Self::kConditionalChain {
            this as *mut ConditionalChain
        } else {
            std::ptr::null_mut::<ConditionalChain>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsExpressionStatement(this: *mut Self) -> *mut ExpressionStatement {
        if (*this).node_type() == Self::kExpressionStatement {
            this as *mut ExpressionStatement
        } else {
            std::ptr::null_mut::<ExpressionStatement>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsFunctionDeclaration(this: *mut Self) -> *mut FunctionDeclaration {
        if (*this).node_type() == Self::kFunctionDeclaration {
            this as *mut FunctionDeclaration
        } else {
            std::ptr::null_mut::<FunctionDeclaration>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsFunctionLiteral_const(this: *const Self) -> *const FunctionLiteral {
        if (*this).node_type() == Self::kFunctionLiteral {
            this as *const FunctionLiteral
        } else {
            std::ptr::null::<FunctionLiteral>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsFunctionLiteral(this: *mut Self) -> *mut FunctionLiteral {
        if (*this).node_type() == Self::kFunctionLiteral {
            this as *mut FunctionLiteral
        } else {
            std::ptr::null_mut::<FunctionLiteral>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsIfStatement(this: *mut Self) -> *mut IfStatement {
        if (*this).node_type() == Self::kIfStatement {
            this as *mut IfStatement
        } else {
            std::ptr::null_mut::<IfStatement>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsLiteral_const(this: *const Self) -> *const Literal {
        if (*this).node_type() == Self::kLiteral { this as *const Literal } else { std::ptr::null::<Literal>() }
    }

    #[inline(always)]
    pub unsafe fn AsLiteral(this: *mut Self) -> *mut Literal {
        if (*this).node_type() == Self::kLiteral { this as *mut Literal } else { std::ptr::null_mut::<Literal>() }
    }

    #[inline(always)]
    pub unsafe fn AsNaryOperation(this: *mut Self) -> *mut NaryOperation {
        if (*this).node_type() == Self::kNaryOperation {
            this as *mut NaryOperation
        } else {
            std::ptr::null_mut::<NaryOperation>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsObjectLiteral_const(this: *const Self) -> *const ObjectLiteral {
        if (*this).node_type() == Self::kObjectLiteral {
            this as *const ObjectLiteral
        } else {
            std::ptr::null::<ObjectLiteral>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsObjectLiteral(this: *mut Self) -> *mut ObjectLiteral {
        if (*this).node_type() == Self::kObjectLiteral {
            this as *mut ObjectLiteral
        } else {
            std::ptr::null_mut::<ObjectLiteral>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsOptionalChain(this: *mut Self) -> *mut OptionalChain {
        if (*this).node_type() == Self::kOptionalChain {
            this as *mut OptionalChain
        } else {
            std::ptr::null_mut::<OptionalChain>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsProperty(this: *mut Self) -> *mut Property {
        if (*this).node_type() == Self::kProperty { this as *mut Property } else { std::ptr::null_mut::<Property>() }
    }

    #[inline(always)]
    pub unsafe fn AsReturnStatement(this: *mut Self) -> *mut ReturnStatement {
        if (*this).node_type() == Self::kReturnStatement {
            this as *mut ReturnStatement
        } else {
            std::ptr::null_mut::<ReturnStatement>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsSpread(this: *mut Self) -> *mut Spread {
        if (*this).node_type() == Self::kSpread { this as *mut Spread } else { std::ptr::null_mut::<Spread>() }
    }

    #[inline(always)]
    pub unsafe fn AsSuperCallReference(this: *mut Self) -> *mut SuperCallReference {
        if (*this).node_type() == Self::kSuperCallReference {
            this as *mut SuperCallReference
        } else {
            std::ptr::null_mut::<SuperCallReference>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsSuperPropertyReference(this: *mut Self) -> *mut SuperPropertyReference {
        if (*this).node_type() == Self::kSuperPropertyReference {
            this as *mut SuperPropertyReference
        } else {
            std::ptr::null_mut::<SuperPropertyReference>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsSwitchStatement(this: *mut Self) -> *mut SwitchStatement {
        if (*this).node_type() == Self::kSwitchStatement {
            this as *mut SwitchStatement
        } else {
            std::ptr::null_mut::<SwitchStatement>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsThrow(this: *mut Self) -> *mut Throw {
        if (*this).node_type() == Self::kThrow { this as *mut Throw } else { std::ptr::null_mut::<Throw>() }
    }

    #[inline(always)]
    pub unsafe fn AsUnaryOperation(this: *mut Self) -> *mut UnaryOperation {
        if (*this).node_type() == Self::kUnaryOperation {
            this as *mut UnaryOperation
        } else {
            std::ptr::null_mut::<UnaryOperation>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsVariableDeclaration(this: *mut Self) -> *mut VariableDeclaration {
        if (*this).node_type() == Self::kVariableDeclaration {
            this as *mut VariableDeclaration
        } else {
            std::ptr::null_mut::<VariableDeclaration>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsVariableProxy_const(this: *const Self) -> *const VariableProxy {
        if (*this).node_type() == Self::kVariableProxy {
            this as *const VariableProxy
        } else {
            std::ptr::null::<VariableProxy>()
        }
    }

    #[inline(always)]
    pub unsafe fn AsVariableProxy(this: *mut Self) -> *mut VariableProxy {
        if (*this).node_type() == Self::kVariableProxy {
            this as *mut VariableProxy
        } else {
            std::ptr::null_mut::<VariableProxy>()
        }
    }

    #[inline(always)]
    pub unsafe fn IsArrayLiteral(self) -> bool { self.node_type() == Self::kArrayLiteral }

    #[inline(always)]
    pub unsafe fn IsAssignment(self) -> bool { self.node_type() == Self::kAssignment }

    #[inline(always)]
    pub unsafe fn IsBinaryOperation(self) -> bool { self.node_type() == Self::kBinaryOperation }

    #[inline(always)]
    pub unsafe fn IsBlock(self) -> bool { self.node_type() == Self::kBlock }

    #[inline(always)]
    pub unsafe fn IsCall(self) -> bool { self.node_type() == Self::kCall }

    #[inline(always)]
    pub unsafe fn IsCallNew(self) -> bool { self.node_type() == Self::kCallNew }

    #[inline(always)]
    pub unsafe fn IsClassLiteral(self) -> bool { self.node_type() == Self::kClassLiteral }

    #[inline(always)]
    pub unsafe fn IsConditionalChain(self) -> bool { self.node_type() == Self::kConditionalChain }

    #[inline(always)]
    pub unsafe fn IsEmptyParentheses(self) -> bool { self.node_type() == Self::kEmptyParentheses }

    #[inline(always)]
    pub unsafe fn IsEmptyStatement(self) -> bool { self.node_type() == Self::kEmptyStatement }

    #[inline(always)]
    pub unsafe fn IsExpressionStatement(self) -> bool { self.node_type() == Self::kExpressionStatement }

    #[inline(always)]
    pub unsafe fn IsFunctionDeclaration(self) -> bool { self.node_type() == Self::kFunctionDeclaration }

    #[inline(always)]
    pub unsafe fn IsFunctionLiteral(self) -> bool { self.node_type() == Self::kFunctionLiteral }

    #[inline(always)]
    pub unsafe fn IsIfStatement(self) -> bool { self.node_type() == Self::kIfStatement }

    #[inline(always)]
    pub unsafe fn IsImportCallExpression(self) -> bool { self.node_type() == Self::kImportCallExpression }

    #[inline(always)]
    pub unsafe fn IsLiteral(self) -> bool { self.node_type() == Self::kLiteral }

    #[inline(always)]
    pub unsafe fn IsNaryOperation(self) -> bool { self.node_type() == Self::kNaryOperation }

    #[inline(always)]
    pub unsafe fn IsObjectLiteral(self) -> bool { self.node_type() == Self::kObjectLiteral }

    #[inline(always)]
    pub unsafe fn IsOptionalChain(self) -> bool { self.node_type() == Self::kOptionalChain }

    #[inline(always)]
    pub unsafe fn IsProperty(self) -> bool { self.node_type() == Self::kProperty }

    #[inline(always)]
    pub unsafe fn IsReturnStatement(self) -> bool { self.node_type() == Self::kReturnStatement }

    #[inline(always)]
    pub unsafe fn IsSpread(self) -> bool { self.node_type() == Self::kSpread }

    #[inline(always)]
    pub unsafe fn IsSuperCallReference(self) -> bool { self.node_type() == Self::kSuperCallReference }

    #[inline(always)]
    pub unsafe fn IsSuperPropertyReference(self) -> bool { self.node_type() == Self::kSuperPropertyReference }

    #[inline(always)]
    pub unsafe fn IsThisExpression(self) -> bool { self.node_type() == Self::kThisExpression }

    #[inline(always)]
    pub unsafe fn IsThrow(self) -> bool { self.node_type() == Self::kThrow }

    #[inline(always)]
    pub unsafe fn IsVariableDeclaration(self) -> bool { self.node_type() == Self::kVariableDeclaration }

    #[inline(always)]
    pub unsafe fn IsVariableProxy(self) -> bool { self.node_type() == Self::kVariableProxy }

    #[inline(always)]
    pub unsafe fn IsFailureExpression(self) -> bool { self.node_type() == Self::kFailureExpression }
}
