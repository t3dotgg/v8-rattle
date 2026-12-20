// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/class-debug-reader-generator.cc

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_tuple_usize_string_0,
    __optional_storage_base_tuple_usize_string,
};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_CppInclude_d6fb};
use crate::lib::__vector::vector::{vector_BitField, vector_Field, vector_const_ClassType_ptr};
use crate::lib::initializer_list::initializer_list;
use crate::lib::set::set_CppInclude;
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734,
};
use crate::lib::tuple::tuple_usize_string;
use crate::lib::unordered_set::unordered_set_const_ClassType_ptr;
use crate::src::base::logging::V8_Fatal;
use crate::src::torque::ast::ClassFieldIndexInfo;
use crate::src::torque::copies::lib::tuple::get_0_usize_string;
use crate::src::torque::global_context::{CppInclude, GlobalContext, TargetArchitecture};
use crate::src::torque::implementation_visitor::ImplementationVisitor;
use crate::src::torque::source_positions::SourcePosition;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    AggregateType, BitField, BitFieldStructType, ClassType, Field, NameAndType, SizeOf, StructType, Type, TypeBase,
    Type_vtable,
};
use crate::src::torque::utils::{
    CamelifyString, IncludeGuardScope, MessageBuilder, NamespaceScope, StringLiteralQuote,
    torque_Error_i8_array_ref_string_ref_80_ba955,
};
use rt::offset_of;

pub static kTqObjectOverrideDecls: rt::Const<[i8; 269]> = rt::Const::new(rt::chars(b"  std::vector<std::unique_ptr<ObjectProperty>> GetProperties(\n      d::MemoryAccessor accessor) const override;\n  const char* GetName() const override;\n  void Visit(TqObjectVisitor* visitor) const override;\n  bool IsSuperclassOf(const TqObject* other) const override;\n"));

pub type TypeStorage = u32;
pub const kAsStoredInHeap: TypeStorage = 0;
pub const kUncompressed: TypeStorage = 1;

/// An iterator for use in ValueTypeFieldsRange.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueTypeFieldIterator {
    pub type_: *const Type,
    pub index_: usize,
}

impl ValueTypeFieldIterator {
    #[inline]
    pub unsafe fn new(type_: *const Type, index: usize) -> Self { Self { type_, index_: index } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueTypeFieldIterator_Result_ {
    pub name_and_type: NameAndType,
    pub pos: SourcePosition,
    pub offset_bytes: usize,
    pub num_bits: i32,
    pub shift_bits: i32,
}

impl rt::Destroy for ValueTypeFieldIterator_Result_ {
    #[inline(always)]
    unsafe fn destroy(this: *mut ValueTypeFieldIterator_Result_) { ValueTypeFieldIterator_Result_::dtor(this) }
}

impl ValueTypeFieldIterator_Result_ {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NameAndType::dtor(&raw mut (*this).name_and_type); }
}

impl ValueTypeFieldIterator {
    #[inline]
    pub unsafe fn op_deref(ret: *mut ValueTypeFieldIterator_Result_, this: *const Self) {
        let mut struct_type: __Cr_optional_15d95<*const StructType> = Type::StructSupertype((*this).type_);
        if struct_type.__Cr_to_bool_const_b2e93() {
            let field: *const Field = vector_Field::op_index_const(
                rt::ok!(AggregateType::fields(*__Cr_optional_15d95::<*const StructType>::__Cr_op_deref_67575(
                    &raw mut struct_type
                ) as *const AggregateType)),
                (*this).index_,
            );
            {
                NameAndType::torque_ctor_NameAndType_ref_67b48(
                    &raw mut (*ret).name_and_type,
                    &raw const (*field).name_and_type,
                );

                (*ret).pos = (*field).pos;
                (*ret).offset_bytes =
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_const_d5249(&raw const (*field).offset);
                (*ret).num_bits = 0;
                (*ret).shift_bits = 0;
            }
            return;
        }
        let mut type_ = (*this).type_;
        let mut bitfield_start_offset: i32 = 0;
        let type_wrapped_in_smi: __Cr_optional_15d95<*const Type> =
            Type::MatchUnaryGeneric((*this).type_, rt::ok!(TypeOracle::GetSmiTaggedGeneric()));
        if type_wrapped_in_smi.__Cr_to_bool_const_b2e93() {
            type_ = *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_const_d5249(&raw const type_wrapped_in_smi);
            bitfield_start_offset = TargetArchitecture::SmiTagAndShiftSize();
        }
        let bit_field_struct_type: *const BitFieldStructType =
            BitFieldStructType::DynamicCast(type_ as *const TypeBase);
        if !bit_field_struct_type.is_null() {
            let field: *const BitField =
                vector_BitField::op_index_const(BitFieldStructType::fields(bit_field_struct_type), (*this).index_);
            NameAndType::torque_ctor_NameAndType_ref_67b48(
                &raw mut (*ret).name_and_type,
                &raw const (*field).name_and_type,
            );
            (*ret).pos = (*field).pos;
            (*ret).offset_bytes = 0;
            (*ret).num_bits = (*field).num_bits;
            (*ret).shift_bits = (*field).offset.wrapping_add(bitfield_start_offset);
            return;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).index_ = (*this).index_.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.type_ == other.type_ && self.index_ == other.index_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }
}

/// A way to iterate over the fields of structs or bitfield structs. For other
/// types, the iterators returned from begin() and end() are immediately equal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueTypeFieldsRange {
    pub type_: *const Type,
}

impl ValueTypeFieldsRange {
    #[inline]
    pub unsafe fn new(type_: *const Type) -> Self { Self { type_ } }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ValueTypeFieldIterator { ValueTypeFieldIterator::new((*this).type_, 0) }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> ValueTypeFieldIterator {
        let mut index: usize = 0;
        let mut struct_type: __Cr_optional_15d95<*const StructType> = Type::StructSupertype((*this).type_);
        if struct_type.__Cr_to_bool_const_b2e93()
            && *__Cr_optional_15d95::<*const StructType>::__Cr_op_deref_67575(&raw mut struct_type) as *const Type
                != rt::ok!(TypeOracle::GetFloat64OrUndefinedOrHoleType())
        {
            index = vector_Field::size(rt::ok!(AggregateType::fields(
                *__Cr_optional_15d95::<*const StructType>::__Cr_op_deref_67575(&raw mut struct_type)
                    as *const AggregateType
            )));
        }
        let mut type_ = (*this).type_;
        let type_wrapped_in_smi: __Cr_optional_15d95<*const Type> =
            Type::MatchUnaryGeneric((*this).type_, rt::ok!(TypeOracle::GetSmiTaggedGeneric()));
        if type_wrapped_in_smi.__Cr_to_bool_const_b2e93() {
            type_ = *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_const_d5249(&raw const type_wrapped_in_smi);
        }
        let bit_field_struct_type: *const BitFieldStructType =
            BitFieldStructType::DynamicCast(type_ as *const TypeBase);
        if !bit_field_struct_type.is_null() {
            index = vector_BitField::size(BitFieldStructType::fields(bit_field_struct_type));
        }
        ValueTypeFieldIterator::new((*this).type_, index)
    }
}

/// A convenient way to keep track of several different ways that we might need
/// to represent a field's type in the generated C++.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugFieldType {
    pub name_and_type_: NameAndType,
    pub pos_: SourcePosition,
}

impl rt::Destroy for DebugFieldType {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugFieldType) { DebugFieldType::dtor(this) }
}

impl DebugFieldType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NameAndType::dtor(&raw mut (*this).name_and_type_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, field: *const Field) {
        NameAndType::torque_ctor_NameAndType_ref_67b48(
            &raw mut (*this).name_and_type_,
            &raw const (*field).name_and_type,
        );
        (*this).pos_ = (*field).pos;
    }

    #[inline]
    pub unsafe fn ctor_NameAndType_ref(this: *mut Self, name_and_type: *const NameAndType, pos: *const SourcePosition) {
        NameAndType::torque_ctor_NameAndType_ref_67b48(&raw mut (*this).name_and_type_, name_and_type);
        (*this).pos_ = *pos;
    }

    #[inline]
    pub unsafe fn IsTagged(this: *const Self) -> bool {
        ((**((*this).name_and_type_.type_ as *const *const Type_vtable)).IsSubtypeOf)(
            (*this).name_and_type_.type_,
            rt::ok!(TypeOracle::GetTaggedType()),
        )
    }

    /// Returns the type that should be used for this field's value within code
    /// that is compiled as part of the debug helper library. In particular, this
    /// simplifies any tagged type to a plain uintptr_t because the debug helper
    /// compiles without most of the V8 runtime code.
    #[inline]
    pub unsafe fn GetValueType(ret: *mut basic_string<i8>, this: *const Self, storage: TypeStorage) {
        if rt::ok!(Self::IsTagged(this)) {
            <basic_string<i8>>::ctor_0(
                ret,
                if storage == kAsStoredInHeap { c"i::Tagged_t".as_ptr() } else { c"uintptr_t".as_ptr() },
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        // We can't emit a useful error at this point if the constexpr type name is
        // wrong, but we can include a comment that might be helpful.
        {
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                ret,
                {
                    rt::ok!(Self::GetOriginalType(t_1.p(), this, storage));
                    t_1.live()
                },
                c" /*Failing? Ensure constexpr type name is correct, and the necessary #include is in any .tq file*/"
                    .as_ptr(),
            );
        }
    }

    /// Returns the type that should be used to represent a field's type to
    /// debugging tools that have full V8 symbols. The types returned from this
    /// method are resolveable in the v8::internal namespace and may refer to
    /// object types that are not included in the compilation of the debug helper
    /// library.
    #[inline]
    pub unsafe fn GetOriginalType(ret: *mut basic_string<i8>, this: *const Self, storage: TypeStorage) {
        if Type::StructSupertype((*this).name_and_type_.type_).__Cr_to_bool_const_b2e93() {
            // There's no meaningful type we could use here, because the V8 symbols
            // don't have any definition of a C++ struct matching this struct type.
            <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if rt::ok!(Self::IsTagged(this)) {
            let mut field_class_type: __Cr_optional_15d95<*const ClassType> =
                Type::ClassSupertype((*this).name_and_type_.type_);
            {
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_3740(ret, c"v8::internal::".as_ptr(), {
                    if field_class_type.base.base.base.base.base.__Cr_has_value_const_bef97() {
                        rt::ok!(Type::GetGeneratedTNodeTypeName(
                            t_1.p(),
                            *__Cr_optional_15d95::<*const ClassType>::__Cr_op_deref_67575(&raw mut field_class_type)
                                as *const Type
                        ));
                    } else {
                        <basic_string<i8>>::ctor_0(t_1.p(), c"Object".as_ptr(), rt::zeroed!(allocator<i8>));
                    }
                    t_1.live()
                });
            }
            let _result = rt::guard(ret);
            if storage == kAsStoredInHeap {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(ret, {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_2.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8(
                                    t_3.p(),
                                    c"v8::internal::TaggedMember<".as_ptr(),
                                    ret,
                                );
                                t_3.live()
                            },
                            c">".as_ptr(),
                        );
                        t_2.live()
                    });
                }
            }
            core::mem::forget(_result);
            return;
        }
        rt::ok!(((**((*this).name_and_type_.type_ as *const *const Type_vtable)).GetConstexprGeneratedTypeName)(
            ret,
            (*this).name_and_type_.type_
        ));
    }

    /// Returns a C++ expression that evaluates to a string (type `const char*`)
    /// containing the name of the field's type. The types returned from this
    /// method are resolveable in the v8::internal namespace and may refer to
    /// object types that are not included in the compilation of the debug helper
    /// library.
    #[inline]
    pub unsafe fn GetTypeString(ret: *mut basic_string<i8>, this: *const Self, storage: TypeStorage) {
        if rt::ok!(Self::IsTagged(this)) || TypeBase::IsStructType((*this).name_and_type_.type_ as *const TypeBase) {
            // Wrap up the original type in a string literal.
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    ret,
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"\"".as_ptr(), {
                            rt::ok!(Self::GetOriginalType(t_2.p(), this, storage));
                            t_2.live()
                        });
                        t_1.live()
                    },
                    c"\"".as_ptr(),
                );
            }
            return;
        }
        // We require constexpr type names to be resolvable in the v8::internal
        // namespace, according to the contract in debug-helper.h. In order to
        // verify at compile time that constexpr type names are resolvable, we use
        // the type name as a dummy template parameter to a function that just
        // returns its parameter.
        {
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_3.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_4.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(t_5.p(), c"CheckTypeName<".as_ptr(), {
                                        rt::ok!(Self::GetValueType(t_6.p(), this, storage));
                                        t_6.live()
                                    });
                                    t_5.live()
                                },
                                c">(\"".as_ptr(),
                            );
                            t_4.live()
                        },
                        {
                            rt::ok!(Self::GetOriginalType(t_7.p(), this, storage));
                            t_7.live()
                        },
                    );
                    t_3.live()
                },
                c"\")".as_ptr(),
            );
        }
    }

    /// Returns the field's size in bytes.
    #[inline]
    pub unsafe fn GetSize(this: *const Self) -> usize {
        rt::local!(opt_size, __Cr_optional_695cf<tuple_usize_string, __optional_move_base_tuple_usize_string_0>);
        rt::ok!(SizeOf(opt_size, (*this).name_and_type_.type_));
        let _opt_size = rt::guard(opt_size);
        if !__optional_storage_base_tuple_usize_string::__Cr_has_value_const_c7ad7(
            &raw const (*opt_size).base.base.base.base.base,
        ) {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, MessageBuilder);
                MessageBuilder::Position(
                    {
                        torque_Error_i8_array_ref_string_ref_80_ba955::<24>(
                            t_1.p(),
                            rt::literal(b"Size required for type \0"),
                            {
                                rt::ok!(Type::ToString(t_2.p(), (*this).name_and_type_.type_));
                                t_2.live()
                            },
                        );
                        t_1.live()
                    },
                    (*this).pos_,
                );
            }
            return 0;
        }
        *get_0_usize_string(
            __Cr_optional_695cf::<tuple_usize_string, __optional_move_base_tuple_usize_string_0>::__Cr_op_deref_6c06b(
                opt_size,
            ),
        )
    }

    /// Returns the name of the function for getting this field's address.
    #[inline]
    pub unsafe fn GetAddressGetter(ret: *mut basic_string<i8>, this: *mut Self) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Get".as_ptr(), {
                        CamelifyString(t_2.p(), &raw const (*this).name_and_type_.name);
                        t_2.live()
                    });
                    t_1.live()
                },
                c"Address".as_ptr(),
            );
        }
    }
}

/// Emits a function to get the address of a field within a class, based on the
/// member variable {address_}, which is a tagged pointer. Example
/// implementation:
///
/// uintptr_t TqFixedArray::GetObjectsAddress() const {
///   return address_ - i::kHeapObjectTag + 16;
/// }
pub unsafe fn GenerateFieldAddressAccessor(
    field: *const Field,
    class_name: *const basic_string<i8>,
    h_contents: *mut ostream,
    cc_contents: *mut ostream,
) {
    rt::local!(debug_field_type, DebugFieldType);
    DebugFieldType::ctor(debug_field_type, field);
    let _debug_field_type = rt::guard(debug_field_type);
    let mut address_getter = rt::room!(basic_string<i8>);
    DebugFieldType::GetAddressGetter(&raw mut address_getter, debug_field_type);
    let _address_getter = rt::guard(&raw mut address_getter);
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(h_contents, c"  uintptr_t ".as_ptr()),
            &raw const address_getter,
        ),
        c"() const;\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(cc_contents, c"\nuintptr_t Tq".as_ptr()),
                    class_name,
                ),
                c"::".as_ptr(),
            ),
            &raw const address_getter,
        ),
        c"() const {\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(cc_contents, c"  return address_ - i::kHeapObjectTag + ".as_ptr()),
            *__Cr_optional_15d95::<usize>::__Cr_op_deref_const_d5249(&raw const (*field).offset),
        ),
        c";\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(cc_contents, c"}\n".as_ptr());
}

/// Emits a function to get the value of a field, or the value from an indexed
/// position within an array field, based on the member variable {address_},
/// which is a tagged pointer, and the parameter {accessor}, a function pointer
/// that allows for fetching memory from the debuggee. The returned result
/// includes both a "validity", indicating whether the memory could be fetched,
/// and the fetched value. If the field contains tagged data, then these
/// functions call EnsureDecompressed to expand compressed data. Example:
///
/// Value<uintptr_t> TqMap::GetPrototypeValue(d::MemoryAccessor accessor) const {
///   i::Tagged_t value{};
///   d::MemoryAccessResult validity = accessor(
///       GetPrototypeAddress(),
///       reinterpret_cast<uint8_t*>(&value),
///       sizeof(value));
///   return {validity, EnsureDecompressed(value, address_)};
/// }
///
/// For array fields, an offset parameter is included. Example:
///
/// Value<uintptr_t> TqFixedArray::GetObjectsValue(d::MemoryAccessor accessor,
///                                                size_t offset) const {
///   i::Tagged_t value{};
///   d::MemoryAccessResult validity = accessor(
///       GetObjectsAddress() + offset * sizeof(value),
///       reinterpret_cast<uint8_t*>(&value),
///       sizeof(value));
///   return {validity, EnsureDecompressed(value, address_)};
/// }
pub unsafe fn GenerateFieldValueAccessor(
    field: *const Field,
    class_name: *const basic_string<i8>,
    h_contents: *mut ostream,
    cc_contents: *mut ostream,
) {
    // Currently not implemented for struct fields.
    if Type::StructSupertype((*field).name_and_type.type_).__Cr_to_bool_const_b2e93() {
        return;
    }
    rt::local!(debug_field_type, DebugFieldType);
    DebugFieldType::ctor(debug_field_type, field);
    let _debug_field_type = rt::guard(debug_field_type);
    let mut address_getter = rt::room!(basic_string<i8>);
    DebugFieldType::GetAddressGetter(&raw mut address_getter, debug_field_type);
    let _address_getter = rt::guard(&raw mut address_getter);
    let mut field_getter = rt::room!(basic_string<i8>);
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            &raw mut field_getter,
            {
                op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"Get".as_ptr(), {
                    CamelifyString(t_2.p(), &raw const (*field).name_and_type.name);
                    t_2.live()
                });
                t_1.live()
            },
            c"Value".as_ptr(),
        );
    }
    let _field_getter = rt::guard(&raw mut field_getter);
    rt::local!(index_param, basic_string<i8>);
    <basic_string<i8>>::ctor(index_param);
    let _index_param = rt::guard(index_param);
    rt::local!(index_offset, basic_string<i8>);
    <basic_string<i8>>::ctor(index_offset);
    let _index_offset = rt::guard(index_offset);
    if __Cr_optional_15d95::<ClassFieldIndexInfo>::__Cr_to_bool_const_7821f(&raw const (*field).index) {
        <basic_string<i8>>::op_assign_i8_ptr(index_param, c", size_t offset".as_ptr());
        <basic_string<i8>>::op_assign_i8_ptr(index_offset, c" + offset * sizeof(value)".as_ptr());
    }
    let mut field_value_type = rt::room!(basic_string<i8>);
    rt::ok!(DebugFieldType::GetValueType(&raw mut field_value_type, debug_field_type, kUncompressed));
    let _field_value_type = rt::guard(&raw mut field_value_type);
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(h_contents, c"  Value<".as_ptr()),
                            &raw const field_value_type,
                        ),
                        c"> ".as_ptr(),
                    ),
                    &raw const field_getter,
                ),
                c"(d::MemoryAccessor accessor ".as_ptr(),
            ),
            index_param,
        ),
        c") const;\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(cc_contents, c"\nValue<".as_ptr()),
                                    &raw const field_value_type,
                                ),
                                c"> Tq".as_ptr(),
                            ),
                            class_name,
                        ),
                        c"::".as_ptr(),
                    ),
                    &raw const field_getter,
                ),
                c"(d::MemoryAccessor accessor".as_ptr(),
            ),
            index_param,
        ),
        c") const {\n".as_ptr(),
    );
    {
        rt::temp!(t_3, basic_string<i8>);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(cc_contents, c"  ".as_ptr()), {
                rt::ok!(DebugFieldType::GetValueType(t_3.p(), debug_field_type, kAsStoredInHeap));
                t_3.live()
            }),
            c" value{};\n".as_ptr(),
        );
    }
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(cc_contents, c"  d::MemoryAccessResult validity = accessor(".as_ptr()),
                    &raw const address_getter,
                ),
                c"()".as_ptr(),
            ),
            index_offset,
        ),
        c", reinterpret_cast<uint8_t*>(&value), sizeof(value));\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(cc_contents, c"  return {validity, ".as_ptr()),
            if rt::ok!(DebugFieldType::IsTagged(debug_field_type)) {
                c"EnsureDecompressed(value, address_)".as_ptr()
            } else {
                c"value".as_ptr()
            },
        ),
        c"};\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(cc_contents, c"}\n".as_ptr());
}

/// Emits a portion of the member function GetProperties that is responsible for
/// adding data about the current field to a result vector called "result".
/// Example output:
///
/// std::vector<std::unique_ptr<StructProperty>> prototype_struct_field_list;
/// result.push_back(std::make_unique<ObjectProperty>(
///     "prototype",                                     // Field name
///     "v8::internal::HeapObject",                      // Field type
///     "v8::internal::HeapObject",                      // Decompressed type
///     GetPrototypeAddress(),                           // Field address
///     1,                                               // Number of values
///     8,                                               // Size of value
///     std::move(prototype_struct_field_list),          // Struct fields
///     d::PropertyKind::kSingle));                      // Field kind
///
/// In builds with pointer compression enabled, the field type for tagged values
/// is "v8::internal::TaggedValue" (a four-byte class) and the decompressed type
/// is a normal Object subclass that describes the expanded eight-byte type.
///
/// If the field is an array, then its length is fetched from the debuggee. This
/// could fail if the debuggee has incomplete memory, so the "validity" from that
/// fetch is used to determine the result PropertyKind, which will say whether
/// the array's length is known.
///
/// If the field's type is a struct, then a local variable is created and filled
/// with descriptions of each of the struct's fields. The type and decompressed
/// type in the ObjectProperty are set to the empty string, to indicate to the
/// caller that the struct fields vector should be used instead.
///
/// The following example is an array of structs, so it uses both of the optional
/// components described above:
///
/// std::vector<std::unique_ptr<StructProperty>> descriptors_struct_field_list;
/// descriptors_struct_field_list.push_back(std::make_unique<StructProperty>(
///     "key",                                // Struct field name
///     "v8::internal::PrimitiveHeapObject",  // Struct field type
///     "v8::internal::PrimitiveHeapObject",  // Struct field decompressed type
///     0,                                    // Byte offset within struct data
///     0,                                    // Bitfield size (0=not a bitfield)
///     0));                                  // Bitfield shift
/// // The line above is repeated for other struct fields. Omitted here.
/// // Fetch the slice.
/// auto indexed_field_slice_descriptors =
///     TqDebugFieldSliceDescriptorArrayDescriptors(accessor, address_);
/// if (indexed_field_slice_descriptors.validity == d::MemoryAccessResult::kOk) {
///   result.push_back(std::make_unique<ObjectProperty>(
///     "descriptors",                                 // Field name
///     "",                                            // Field type
///     "",                                            // Decompressed type
///     address_ - i::kHeapObjectTag +
///     std::get<1>(indexed_field_slice_descriptors.value), // Field address
///     std::get<2>(indexed_field_slice_descriptors.value), // Number of values
///     12,                                            // Size of value
///     std::move(descriptors_struct_field_list),      // Struct fields
///     GetArrayKind(indexed_field_slice_descriptors.validity)));  // Field kind
/// }
pub unsafe fn GenerateGetPropsChunkForField(
    field: *const Field,
    get_props_impl: *mut ostream,
    class_name: *mut basic_string<i8>,
) {
    rt::local!(debug_field_type, DebugFieldType);
    DebugFieldType::ctor(debug_field_type, field);
    let _debug_field_type = rt::guard(debug_field_type);
    // If the current field is a struct or bitfield struct, create a vector
    // describing its fields. Otherwise this vector will be empty.
    let mut struct_field_list = rt::room!(basic_string<i8>);
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
        &raw mut struct_field_list,
        &raw const (*field).name_and_type.name,
        c"_struct_field_list".as_ptr(),
    );
    let _struct_field_list = rt::guard(&raw mut struct_field_list);
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(get_props_impl, c"  std::vector<std::unique_ptr<StructProperty>> ".as_ptr()),
            &raw const struct_field_list,
        ),
        c";\n".as_ptr(),
    );
    let mut range_1: ValueTypeFieldsRange = ValueTypeFieldsRange::new((*field).name_and_type.type_);
    let mut begin_1: ValueTypeFieldIterator = ValueTypeFieldsRange::begin(&raw mut range_1);
    let end_1: ValueTypeFieldIterator = rt::ok!(ValueTypeFieldsRange::end(&raw mut range_1));
    while begin_1.op_ne(end_1) {
        {
            let mut struct_field = rt::room!(ValueTypeFieldIterator_Result_);
            rt::ok!(ValueTypeFieldIterator::op_deref(&raw mut struct_field, &raw const begin_1));
            let _struct_field = rt::guard(&raw mut struct_field);
            rt::local!(struct_field_type, DebugFieldType);
            DebugFieldType::ctor_NameAndType_ref(
                struct_field_type,
                &raw const struct_field.name_and_type,
                &raw const struct_field.pos,
            );
            let _struct_field_type = rt::guard(struct_field_type);
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_i8_char_traits_i8_allocator_i8(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    op_shl_i8_char_traits_i8_allocator_i8(
                                                        op_shl_char_traits_i8_i8_ptr(
                                                            op_shl_i8_char_traits_i8_allocator_i8(
                                                                op_shl_char_traits_i8_i8_ptr(
                                                                    get_props_impl,
                                                                    c"  ".as_ptr(),
                                                                ),
                                                                &raw const struct_field_list,
                                                            ),
                                                            c".push_back(std::make_unique<StructProperty>(\"".as_ptr(),
                                                        ),
                                                        &raw const struct_field.name_and_type.name,
                                                    ),
                                                    c"\", ".as_ptr(),
                                                ),
                                                {
                                                    rt::ok!(DebugFieldType::GetTypeString(
                                                        t_1.p(),
                                                        struct_field_type,
                                                        kAsStoredInHeap
                                                    ));
                                                    t_1.live()
                                                },
                                            ),
                                            c", ".as_ptr(),
                                        ),
                                        struct_field.offset_bytes,
                                    ),
                                    c", ".as_ptr(),
                                ),
                                struct_field.num_bits,
                            ),
                            c", ".as_ptr(),
                        ),
                        struct_field.shift_bits,
                    ),
                    c"));\n".as_ptr(),
                );
            }
        }
        ValueTypeFieldIterator::op_inc(&raw mut begin_1);
    }
    {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut struct_field_list, {
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_2.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8(
                        t_3.p(),
                        c"std::move(".as_ptr(),
                        &raw const struct_field_list,
                    );
                    t_3.live()
                },
                c")".as_ptr(),
            );
            t_2.live()
        });
    }
    // The number of values and property kind for non-indexed properties:
    rt::local!(count_value, basic_string<i8>);
    <basic_string<i8>>::ctor_0(count_value, c"1".as_ptr(), rt::zeroed!(allocator<i8>));
    let _count_value = rt::guard(count_value);
    rt::local!(property_kind, basic_string<i8>);
    <basic_string<i8>>::ctor_0(property_kind, c"d::PropertyKind::kSingle".as_ptr(), rt::zeroed!(allocator<i8>));
    let _property_kind = rt::guard(property_kind);
    // If the field is indexed, emit a fetch of the array length, and change
    // count_value and property_kind to be the correct values for an array.
    if __Cr_optional_15d95::<ClassFieldIndexInfo>::__Cr_to_bool_const_7821f(&raw const (*field).index) {
        let mut indexed_field_slice = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8(
            &raw mut indexed_field_slice,
            c"indexed_field_slice_".as_ptr(),
            &raw const (*field).name_and_type.name,
        );
        let _indexed_field_slice = rt::guard(&raw mut indexed_field_slice);
        {
            rt::temp!(t_4, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(get_props_impl, c"  auto ".as_ptr()),
                                    &raw const indexed_field_slice,
                                ),
                                c" = ".as_ptr(),
                            ),
                            c"TqDebugFieldSlice".as_ptr(),
                        ),
                        class_name,
                    ),
                    {
                        CamelifyString(t_4.p(), &raw const (*field).name_and_type.name);
                        t_4.live()
                    },
                ),
                c"(accessor, address_);\n".as_ptr(),
            );
        }
        let mut validity = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut validity,
            &raw const indexed_field_slice,
            c".validity".as_ptr(),
        );
        let _validity = rt::guard(&raw mut validity);
        let mut value = rt::room!(basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            &raw mut value,
            &raw const indexed_field_slice,
            c".value".as_ptr(),
        );
        let _value = rt::guard(&raw mut value);
        {
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(property_kind, {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_5.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_6.p(), c"GetArrayKind(".as_ptr(), &raw const validity);
                        t_6.live()
                    },
                    c")".as_ptr(),
                );
                t_5.live()
            });
        }
        {
            rt::temp!(t_7, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(get_props_impl, c"  if (".as_ptr()), &raw const validity), c" == d::MemoryAccessResult::kOk) {\n".as_ptr()), c"    result.push_back(std::make_unique<ObjectProperty>(\"".as_ptr()), &raw const (*field).name_and_type.name), c"\", ".as_ptr()), {
                rt::ok!(DebugFieldType::GetTypeString(t_7.p(), debug_field_type, kAsStoredInHeap));
                t_7.live()
            }), c", ".as_ptr()), c"address_ - i::kHeapObjectTag + std::get<1>(".as_ptr()), &raw const value), c"), ".as_ptr()), c"std::get<2>(".as_ptr()), &raw const value), c")".as_ptr()), c", ".as_ptr()), rt::ok!(DebugFieldType::GetSize(debug_field_type))), c", ".as_ptr()), &raw const struct_field_list), c", ".as_ptr()), property_kind), c"));\n".as_ptr()), c"  }\n".as_ptr());
        }
        return;
    }
    {
        rt::temp!(t_8, basic_string<i8>);
        rt::temp!(t_9, basic_string<i8>);
        op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(get_props_impl, c"  result.push_back(std::make_unique<ObjectProperty>(\"".as_ptr()), &raw const (*field).name_and_type.name), c"\", ".as_ptr()), {
            rt::ok!(DebugFieldType::GetTypeString(t_8.p(), debug_field_type, kAsStoredInHeap));
            t_8.live()
        }), c", ".as_ptr()), {
            DebugFieldType::GetAddressGetter(t_9.p(), debug_field_type);
            t_9.live()
        }), c"(), ".as_ptr()), count_value), c", ".as_ptr()), rt::ok!(DebugFieldType::GetSize(debug_field_type))), c", ".as_ptr()), &raw const struct_field_list), c", ".as_ptr()), property_kind), c"));\n".as_ptr());
    }
}

/// For any Torque-defined class Foo, this function generates a class TqFoo which
/// allows for convenient inspection of objects of type Foo in a crash dump or
/// time travel session (where we can't just run the object printer). The
/// generated class looks something like this:
///
/// class TqFoo : public TqParentOfFoo {
///  public:
///   // {address} is an uncompressed tagged pointer.
///   inline TqFoo(uintptr_t address) : TqParentOfFoo(address) {}
///
///   // Creates and returns a list of this object's properties.
///   std::vector<std::unique_ptr<ObjectProperty>> GetProperties(
///       d::MemoryAccessor accessor) const override;
///
///   // Returns the name of this class, "v8::internal::Foo".
///   const char* GetName() const override;
///
///   // Visitor pattern; implementation just calls visitor->VisitFoo(this).
///   void Visit(TqObjectVisitor* visitor) const override;
///
///   // Returns whether Foo is a superclass of the other object's type.
///   bool IsSuperclassOf(const TqObject* other) const override;
///
///   // Field accessors omitted here (see other comments above).
/// };
///
/// Four output streams are written:
///
/// h_contents:  A header file which gets the class definition above.
/// cc_contents: A cc file which gets implementations of that class's members.
/// visitor:     A stream that is accumulating the definition of the class
///              TqObjectVisitor. Each class Foo gets its own virtual method
///              VisitFoo in TqObjectVisitor.
pub unsafe fn GenerateClassDebugReader(
    type_: *const ClassType,
    h_contents: *mut ostream,
    cc_contents: *mut ostream,
    visitor: *mut ostream,
    done: *mut unordered_set_const_ClassType_ptr,
) {
    // Make sure each class only gets generated once.
    if !unordered_set_const_ClassType_ptr::insert_ClassType_ptr_ref(done, &mut { type_ }).second {
        return;
    }
    let super_type: *const ClassType = ClassType::GetSuperClass(type_);
    // We must emit the classes in dependency order. If the super class hasn't
    // been emitted yet, go handle it first.
    if !super_type.is_null() {
        rt::ok!(GenerateClassDebugReader(super_type, h_contents, cc_contents, visitor, done));
    }
    // Classes with undefined layout don't grant any particular value here and may
    // not correspond with actual C++ classes, so skip them.
    if ClassType::HasUndefinedLayout(type_) {
        return;
    }
    rt::local!(name, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(name, AggregateType::name(type_ as *const AggregateType));
    let _name = rt::guard(name);
    let mut super_name = rt::room!(basic_string<i8>);
    if super_type.is_null() {
        <basic_string<i8>>::ctor_0(&raw mut super_name, c"Object".as_ptr(), rt::zeroed!(allocator<i8>));
    } else {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut super_name,
            AggregateType::name(super_type as *const AggregateType),
        );
    }
    let _super_name = rt::guard(&raw mut super_name);
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(h_contents, c"\nclass Tq".as_ptr()),
                    name,
                ),
                c" : public Tq".as_ptr(),
            ),
            &raw const super_name,
        ),
        c" {\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(h_contents, c" public:\n".as_ptr());
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(h_contents, c"  inline Tq".as_ptr()),
                    name,
                ),
                c"(uintptr_t address) : Tq".as_ptr(),
            ),
            &raw const super_name,
        ),
        c"(address) {}\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(h_contents, kTqObjectOverrideDecls.p() as *const i8);
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(cc_contents, c"\nconst char* Tq".as_ptr()),
            name,
        ),
        c"::GetName() const {\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(cc_contents, c"  return \"v8::internal::".as_ptr()),
            name,
        ),
        c"\";\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(cc_contents, c"}\n".as_ptr());
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(cc_contents, c"\nvoid Tq".as_ptr()), name),
        c"::Visit(TqObjectVisitor* visitor) const {\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(cc_contents, c"  visitor->Visit".as_ptr()),
            name,
        ),
        c"(this);\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(cc_contents, c"}\n".as_ptr());
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(cc_contents, c"\nbool Tq".as_ptr()), name),
        c"::IsSuperclassOf(const TqObject* other) const {\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(
                cc_contents,
                c"  return GetName() != other->GetName() && dynamic_cast<const Tq".as_ptr(),
            ),
            name,
        ),
        c"*>(other) != nullptr;\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(cc_contents, c"}\n".as_ptr());
    // By default, the visitor method for this class just calls the visitor method
    // for this class's parent. This allows custom visitors to only override a few
    // classes they care about without needing to know about the entire hierarchy.
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(visitor, c"  virtual void Visit".as_ptr()),
                    name,
                ),
                c"(const Tq".as_ptr(),
            ),
            name,
        ),
        c"* object) {\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(visitor, c"    Visit".as_ptr()),
            &raw const super_name,
        ),
        c"(object);\n".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(visitor, c"  }\n".as_ptr());
    rt::local!(get_props_impl, stringstream);
    stringstream::ctor(get_props_impl);
    let _get_props_impl = rt::guard(get_props_impl);
    let range_1: *const vector_Field = rt::ok!(AggregateType::fields(type_ as *const AggregateType));
    for field in rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_) {
        if (*field).name_and_type.type_ == rt::ok!(TypeOracle::GetVoidType()) {
            continue;
        }
        if (*field).offset.base.base.base.base.base.__Cr_has_value_const_bef97() {
            GenerateFieldAddressAccessor(field, name, h_contents, cc_contents);
            rt::ok!(GenerateFieldValueAccessor(field, name, h_contents, cc_contents));
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::ok!(GenerateGetPropsChunkForField(
                field,
                (get_props_impl as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), name);
                    t_1.live()
                }
            ));
        }
    }
    op_shl_char_traits_i8_i8_ptr(h_contents, c"};\n".as_ptr());
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(cc_contents, c"\nstd::vector<std::unique_ptr<ObjectProperty>> Tq".as_ptr()),
            name,
        ),
        c"::GetProperties(d::MemoryAccessor accessor) const {\n".as_ptr(),
    );
    // Start by getting the fields from the parent class.
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(
                cc_contents,
                c"  std::vector<std::unique_ptr<ObjectProperty>> result = Tq".as_ptr(),
            ),
            &raw const super_name,
        ),
        c"::GetProperties(accessor);\n".as_ptr(),
    );
    // Then add the fields from this class.
    {
        rt::temp!(t_2, basic_string<i8>);
        op_shl_i8_char_traits_i8_allocator_i8(cc_contents, {
            stringstream::str__const(t_2.p(), get_props_impl);
            t_2.live()
        });
    }
    op_shl_char_traits_i8_i8_ptr(cc_contents, c"  return result;\n".as_ptr());
    op_shl_char_traits_i8_i8_ptr(cc_contents, c"}\n".as_ptr());
}

impl ImplementationVisitor {
    pub unsafe fn GenerateClassDebugReaders(this: *mut Self, output_directory: *const basic_string<i8>) {
        rt::local!(file_name, basic_string<i8>);
        <basic_string<i8>>::ctor_0(file_name, c"class-debug-readers".as_ptr(), rt::zeroed!(allocator<i8>));
        let _file_name = rt::guard(file_name);
        rt::local!(h_contents, stringstream);
        stringstream::ctor(h_contents);
        let _h_contents = rt::guard(h_contents);
        rt::local!(cc_contents, stringstream);
        stringstream::ctor(cc_contents);
        let _cc_contents = rt::guard(cc_contents);
        op_shl_char_traits_i8_i8_ptr(
            (h_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"// Provides the ability to read object properties in\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            (h_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"// postmortem or remote scenarios, where the debuggee's\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            (h_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"// memory is not part of the current process's address\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            (h_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"// space and must be read using a callback function.\n\n".as_ptr(),
        );
        {
            rt::local!(include_guard, IncludeGuardScope);
            {
                rt::temp!(t_1, basic_string<i8>);
                IncludeGuardScope::ctor(
                    include_guard,
                    (h_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                            t_1.p(),
                            file_name,
                            c".h".as_ptr(),
                        );
                        t_1.live()
                    },
                );
            }
            let _include_guard = rt::guard(include_guard);
            op_shl_char_traits_i8_i8_ptr(
                (h_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#include <cstdint>\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                (h_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#include <vector>\n\n".as_ptr(),
            );
            {
                let range_1: *const set_CppInclude = GlobalContext::CppIncludes();
                let mut begin_1: __tree_const_iterator_CppInclude_d6fb =
                    set_CppInclude::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<CppInclude, CppInclude>>(range_1);
                let end_1: __tree_const_iterator_CppInclude_d6fb =
                    set_CppInclude::__Cr_end_const_3a711::<__Cr___tree_node_c55ed<CppInclude, CppInclude>>(range_1);
                while __Cr_op_ne_T_T_76893::<CppInclude, __Cr___tree_node_c55ed<CppInclude, CppInclude>>(begin_1, end_1)
                {
                    let include: *const CppInclude =
                        __tree_const_iterator_CppInclude_d6fb::__Cr_op_deref_const_5e1ef(&raw const begin_1);
                    if CppInclude::csa_selected(include) {
                        {
                            rt::temp!(t_2, basic_string<i8>);
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        (h_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                        c"#include ".as_ptr(),
                                    ),
                                    {
                                        StringLiteralQuote(t_2.p(), &raw const (*include).include_path);
                                        t_2.live()
                                    },
                                ),
                                c"\n".as_ptr(),
                            );
                        }
                    }
                    __tree_const_iterator_CppInclude_d6fb::op_inc(&raw mut begin_1);
                }
            }
            op_shl_char_traits_i8_i8_ptr(
                (h_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n#include \"tools/debug_helper/debug-helper-internal.h\"\n\n".as_ptr(),
            );
            let kWingdiWorkaround: *const i8 =
                c"// Unset a wingdi.h macro that causes conflicts.\n#ifdef GetBValue\n#undef GetBValue\n#endif\n\n"
                    .as_ptr();
            op_shl_char_traits_i8_i8_ptr(
                (h_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                kWingdiWorkaround,
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        (cc_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c"#include \"torque-generated/".as_ptr(),
                    ),
                    file_name,
                ),
                c".h\"\n\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                (cc_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#include \"src/objects/all-objects-inl.h\"\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                (cc_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#include \"torque-generated/debug-macros.h\"\n\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                (cc_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                kWingdiWorkaround,
            );
            op_shl_char_traits_i8_i8_ptr(
                (cc_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"namespace i = v8::internal;\n\n".as_ptr(),
            );
            rt::local!(h_namespaces, NamespaceScope);
            {
                rt::temp!(t_3, [basic_string<i8>; 3]);
                NamespaceScope::ctor(
                    h_namespaces,
                    (h_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            {
                                let a_4 = t_3.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(a_4, c"v8".as_ptr(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::ctor_0(
                                    a_4.add(1),
                                    c"internal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::ctor_0(
                                    a_4.add(2),
                                    c"debug_helper_internal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size_: 3,
                    },
                );
            }
            let _h_namespaces = rt::guard(h_namespaces);
            rt::local!(cc_namespaces, NamespaceScope);
            {
                rt::temp!(t_5, [basic_string<i8>; 3]);
                NamespaceScope::ctor(
                    cc_namespaces,
                    (cc_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            {
                                let a_6 = t_5.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(a_6, c"v8".as_ptr(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::ctor_0(
                                    a_6.add(1),
                                    c"internal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::ctor_0(
                                    a_6.add(2),
                                    c"debug_helper_internal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_5.live()
                        } as *const basic_string<i8>,
                        __size_: 3,
                    },
                );
            }
            let _cc_namespaces = rt::guard(cc_namespaces);
            rt::local!(visitor, stringstream);
            stringstream::ctor(visitor);
            let _visitor = rt::guard(visitor);
            op_shl_char_traits_i8_i8_ptr(
                (visitor as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\nclass TqObjectVisitor {\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                (visitor as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c" public:\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                (visitor as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"  virtual void VisitObject(const TqObject* object) {}\n".as_ptr(),
            );
            let mut done: unordered_set_const_ClassType_ptr = unordered_set_const_ClassType_ptr::new();
            let _done = rt::guard(&raw mut done);
            {
                rt::local!(range_2, vector_const_ClassType_ptr);
                TypeOracle::GetClasses(range_2);
                let _range_2 = rt::guard(range_2);
                for type_ in rt::values(
                    vector_const_ClassType_ptr::begin(range_2).__i_,
                    vector_const_ClassType_ptr::end(range_2).__i_,
                ) {
                    rt::ok!(GenerateClassDebugReader(
                        type_,
                        (h_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        (cc_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        (visitor as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        &raw mut done
                    ));
                }
            }
            op_shl_char_traits_i8_i8_ptr(
                (visitor as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"};\n".as_ptr(),
            );
            {
                rt::temp!(t_7, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    (h_contents as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        stringstream::str__const(t_7.p(), visitor);
                        t_7.live()
                    },
                );
            }
        }
        {
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_11, basic_string<i8>);
            Self::WriteFile(
                this,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_8.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_9.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                        t_10.p(),
                                        output_directory,
                                        c"/".as_ptr(),
                                    );
                                    t_10.live()
                                },
                                file_name,
                            );
                            t_9.live()
                        },
                        c".h".as_ptr(),
                    );
                    t_8.live()
                },
                {
                    stringstream::str__const(t_11.p(), h_contents);
                    t_11.live()
                },
            );
        }
        {
            rt::temp!(t_14, basic_string<i8>);
            rt::temp!(t_13, basic_string<i8>);
            rt::temp!(t_12, basic_string<i8>);
            rt::temp!(t_15, basic_string<i8>);
            Self::WriteFile(
                this,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_12.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_13.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                        t_14.p(),
                                        output_directory,
                                        c"/".as_ptr(),
                                    );
                                    t_14.live()
                                },
                                file_name,
                            );
                            t_13.live()
                        },
                        c".cc".as_ptr(),
                    );
                    t_12.live()
                },
                {
                    stringstream::str__const(t_15.p(), cc_contents);
                    t_15.live()
                },
            );
        }
    }
}
