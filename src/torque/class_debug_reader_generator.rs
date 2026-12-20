// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/class-debug-reader-generator.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalMoveBaseUsizeTuple, OptionalStorageBaseUsizeTuple, optional, optional_2};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::set::SetCppInclude;
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{add_move, add_move_move, add_move_str, add_str, add_str_move, add_str_string, basic_string};
use crate::lib::tree::{TreeConstIteratorCppInclude, __tree_node, ne_tree_const_iterator};
use crate::lib::tuple::{TupleStringBasicStringUsize, get_0_tuple_ref};
use crate::lib::unordered_set::UnorderedSetClassType;
use crate::lib::vector::{VectorBitField, VectorClassType, VectorField};
use crate::src::base::logging::unreachable;
use crate::src::torque::ast::ClassFieldIndexInfo;
use crate::src::torque::global_context::{CppInclude, GlobalContext, TargetArchitecture};
use crate::src::torque::implementation_visitor::ImplementationVisitor;
use crate::src::torque::source_positions::SourcePosition;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    AggregateType, BitField, BitFieldStructType, ClassType, Field, NameAndType, StructType, Type, TypeBase, TypeVtable,
    size_of_,
};
use crate::src::torque::utils::{
    IncludeGuardScope, MessageBuilder, NamespaceScope, camelify_string, error_i8_5, string_literal_quote,
};
use rt::offset_of;

pub static TQ_OBJECT_OVERRIDE_DECLS: rt::Const<[i8; 269]> = rt::Const::new(rt::chars(b"  std::vector<std::unique_ptr<ObjectProperty>> GetProperties(\n      d::MemoryAccessor accessor) const override;\n  const char* GetName() const override;\n  void Visit(TqObjectVisitor* visitor) const override;\n  bool IsSuperclassOf(const TqObject* other) const override;\n"));

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TypeStorage {
    AsStoredInHeap,
    Uncompressed,
}

/// An iterator for use in ValueTypeFieldsRange.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueTypeFieldIterator {
    pub type_: *const Type,
    pub index: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueTypeFieldIteratorResult {
    pub name_and_type: NameAndType,
    pub pos: SourcePosition,
    pub offset_bytes: usize,
    pub num_bits: i32,
    pub shift_bits: i32,
}

impl rt::Destroy for ValueTypeFieldIteratorResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut ValueTypeFieldIteratorResult) { ValueTypeFieldIteratorResult::destroy(this) }
}

impl ValueTypeFieldIterator {
    #[inline]
    pub unsafe fn new(type_: *const Type, index: usize) -> Self { Self { type_, index } }
}

impl ValueTypeFieldIteratorResult {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NameAndType::destroy(&raw mut (*this).name_and_type); }
}

impl ValueTypeFieldIterator {
    #[inline]
    pub unsafe fn deref(ret: *mut ValueTypeFieldIteratorResult, this: *const Self) {
        let mut struct_type: optional<*const StructType> = Type::struct_supertype((*this).type_);
        if struct_type.to_bool() {
            let field: *const Field = VectorField::index_const(
                rt::ok!(AggregateType::fields(
                    *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const AggregateType
                )),
                (*this).index,
            );
            {
                NameAndType::construct_copy(&raw mut (*ret).name_and_type, &raw const (*field).name_and_type);

                (*ret).pos = (*field).pos;
                (*ret).offset_bytes = *optional::<usize>::deref(&raw const (*field).offset);
                (*ret).num_bits = 0;
                (*ret).shift_bits = 0;
            }
            return;
        }
        let mut type_ = (*this).type_;
        let mut bitfield_start_offset: i32 = 0;
        let type_wrapped_in_smi: optional<*const Type> =
            Type::match_unary_generic((*this).type_, rt::ok!(TypeOracle::get_smi_tagged_generic()));
        if type_wrapped_in_smi.to_bool() {
            type_ = *optional::<*const Type>::deref(&raw const type_wrapped_in_smi);
            bitfield_start_offset = TargetArchitecture::smi_tag_and_shift_size();
        }
        let bit_field_struct_type: *const BitFieldStructType =
            BitFieldStructType::dynamic_cast(type_ as *const TypeBase);
        if !bit_field_struct_type.is_null() {
            let field: *const BitField =
                VectorBitField::index_const(BitFieldStructType::fields(bit_field_struct_type), (*this).index);
            NameAndType::construct_copy(&raw mut (*ret).name_and_type, &raw const (*field).name_and_type);
            (*ret).pos = (*field).pos;
            (*ret).offset_bytes = 0;
            (*ret).num_bits = (*field).num_bits;
            (*ret).shift_bits = (*field).offset.wrapping_add(bitfield_start_offset);
            return;
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).index = (*this).index.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.type_ == other.type_ && self.index == other.index }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }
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
        let mut struct_type: optional<*const StructType> = Type::struct_supertype((*this).type_);
        if struct_type.to_bool()
            && *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const Type
                != rt::ok!(TypeOracle::get_float64_or_undefined_or_hole_type())
        {
            index = VectorField::size(rt::ok!(AggregateType::fields(*optional::<*const StructType>::deref_mut(
                &raw mut struct_type
            ) as *const AggregateType)));
        }
        let mut type_ = (*this).type_;
        let type_wrapped_in_smi: optional<*const Type> =
            Type::match_unary_generic((*this).type_, rt::ok!(TypeOracle::get_smi_tagged_generic()));
        if type_wrapped_in_smi.to_bool() {
            type_ = *optional::<*const Type>::deref(&raw const type_wrapped_in_smi);
        }
        let bit_field_struct_type: *const BitFieldStructType =
            BitFieldStructType::dynamic_cast(type_ as *const TypeBase);
        if !bit_field_struct_type.is_null() {
            index = VectorBitField::size(BitFieldStructType::fields(bit_field_struct_type));
        }
        ValueTypeFieldIterator::new((*this).type_, index)
    }
}

/// A convenient way to keep track of several different ways that we might need
/// to represent a field's type in the generated C++.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugFieldType {
    pub name_and_type: NameAndType,
    pub pos: SourcePosition,
}

impl DebugFieldType {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NameAndType::destroy(&raw mut (*this).name_and_type); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, field: *const Field) {
        NameAndType::construct_copy(&raw mut (*this).name_and_type, &raw const (*field).name_and_type);
        (*this).pos = (*field).pos;
    }

    #[inline]
    pub unsafe fn construct_with_name_and_type(
        this: *mut Self,
        name_and_type: *const NameAndType,
        pos: *const SourcePosition,
    ) {
        NameAndType::construct_copy(&raw mut (*this).name_and_type, name_and_type);
        (*this).pos = *pos;
    }

    #[inline]
    pub unsafe fn is_tagged(this: *const Self) -> bool {
        ((**((*this).name_and_type.type_ as *const *const TypeVtable)).is_subtype_of)(
            (*this).name_and_type.type_,
            rt::ok!(TypeOracle::get_tagged_type()),
        )
    }

    /// Returns the type that should be used for this field's value within code
    /// that is compiled as part of the debug helper library. In particular, this
    /// simplifies any tagged type to a plain uintptr_t because the debug helper
    /// compiles without most of the V8 runtime code.
    #[inline]
    pub unsafe fn get_value_type(ret: *mut basic_string<i8>, this: *const Self, storage: TypeStorage) {
        if rt::ok!(Self::is_tagged(this)) {
            <basic_string<i8>>::construct_with_s(
                ret,
                if matches!(storage, TypeStorage::AsStoredInHeap) {
                    c"i::Tagged_t".as_ptr()
                } else {
                    c"uintptr_t".as_ptr()
                },
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        // We can't emit a useful error at this point if the constexpr type name is
        // wrong, but we can include a comment that might be helpful.
        {
            rt::temp!(t, basic_string<i8>);
            add_move_str(
                ret,
                {
                    rt::ok!(Self::get_original_type(t.p(), this, storage));
                    t.live()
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
    pub unsafe fn get_original_type(ret: *mut basic_string<i8>, this: *const Self, storage: TypeStorage) {
        if Type::struct_supertype((*this).name_and_type.type_).to_bool() {
            // There's no meaningful type we could use here, because the V8 symbols
            // don't have any definition of a C++ struct matching this struct type.
            <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if rt::ok!(Self::is_tagged(this)) {
            let mut field_class_type: optional<*const ClassType> = Type::class_supertype((*this).name_and_type.type_);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(ret, c"v8::internal::".as_ptr(), {
                    if field_class_type.base.base.base.base.base.has_value() {
                        rt::ok!(Type::get_generated_t_node_type_name(
                            t.p(),
                            *optional::<*const ClassType>::deref_mut(&raw mut field_class_type) as *const Type
                        ));
                    } else {
                        <basic_string<i8>>::construct_with_s(t.p(), c"Object".as_ptr(), rt::zeroed!(allocator<i8>));
                    }
                    t.live()
                });
            }
            let _result = rt::guard(ret);
            if matches!(storage, TypeStorage::AsStoredInHeap) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::assign_move(ret, {
                        add_move_str(
                            t_2.p(),
                            {
                                add_str(t.p(), c"v8::internal::TaggedMember<".as_ptr(), ret);
                                t.live()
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
        rt::ok!(((**((*this).name_and_type.type_ as *const *const TypeVtable)).get_constexpr_generated_type_name)(
            ret,
            (*this).name_and_type.type_
        ));
    }

    /// Returns a C++ expression that evaluates to a string (type `const char*`)
    /// containing the name of the field's type. The types returned from this
    /// method are resolveable in the v8::internal namespace and may refer to
    /// object types that are not included in the compilation of the debug helper
    /// library.
    #[inline]
    pub unsafe fn get_type_string(ret: *mut basic_string<i8>, this: *const Self, storage: TypeStorage) {
        if rt::ok!(Self::is_tagged(this)) || TypeBase::is_struct_type((*this).name_and_type.type_ as *const TypeBase) {
            // Wrap up the original type in a string literal.
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    ret,
                    {
                        add_str_move(t_2.p(), c"\"".as_ptr(), {
                            rt::ok!(Self::get_original_type(t.p(), this, storage));
                            t.live()
                        });
                        t_2.live()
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
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            add_move_str(
                ret,
                {
                    add_move_move(
                        t_3.p(),
                        {
                            add_move_str(
                                t_4.p(),
                                {
                                    add_str_move(t_2.p(), c"CheckTypeName<".as_ptr(), {
                                        rt::ok!(Self::get_value_type(t.p(), this, storage));
                                        t.live()
                                    });
                                    t_2.live()
                                },
                                c">(\"".as_ptr(),
                            );
                            t_4.live()
                        },
                        {
                            rt::ok!(Self::get_original_type(t_5.p(), this, storage));
                            t_5.live()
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
    pub unsafe fn get_size(this: *const Self) -> usize {
        rt::local!(opt_size, optional_2<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>);
        rt::ok!(size_of_(opt_size, (*this).name_and_type.type_));
        let _opt_size = rt::guard(opt_size);
        if !OptionalStorageBaseUsizeTuple::has_value_2(&raw const (*opt_size).base.base.base.base.base) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_5::<24, *mut basic_string<i8>, basic_string<i8>>(
                            t_2.p(),
                            rt::literal(b"Size required for type \0"),
                            {
                                rt::ok!(Type::to_string(t.p(), (*this).name_and_type.type_));
                                t.live()
                            },
                        );
                        t_2.live()
                    },
                    (*this).pos,
                );
            }
            return 0;
        }
        *get_0_tuple_ref::<usize, basic_string<i8>>(
            optional_2::<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>::deref_mut(opt_size),
        )
    }

    /// Returns the name of the function for getting this field's address.
    #[inline]
    pub unsafe fn get_address_getter(ret: *mut basic_string<i8>, this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                ret,
                {
                    add_str_move(t_2.p(), c"Get".as_ptr(), {
                        camelify_string(t.p(), &raw const (*this).name_and_type.name);
                        t.live()
                    });
                    t_2.live()
                },
                c"Address".as_ptr(),
            );
        }
    }
}

impl rt::Destroy for DebugFieldType {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugFieldType) { DebugFieldType::destroy(this) }
}

/// Emits a function to get the address of a field within a class, based on the
/// member variable {address}, which is a tagged pointer. Example
/// implementation:
///
/// uintptr_t TqFixedArray::get_objects_address() const {
///   return address - i::HEAP_OBJECT_TAG + 16;
/// }
pub unsafe fn generate_field_address_accessor(
    field: *const Field,
    class_name: *const basic_string<i8>,
    h_contents: *mut basic_ostream,
    cc_contents: *mut basic_ostream,
) {
    rt::local!(debug_field_type, DebugFieldType);
    DebugFieldType::construct(debug_field_type, field);
    let _debug_field_type = rt::guard(debug_field_type);
    let mut address_getter = rt::room!(basic_string<i8>);
    DebugFieldType::get_address_getter(&raw mut address_getter, debug_field_type);
    let _address_getter = rt::guard(&raw mut address_getter);
    print_str(
        print_string(print_str(h_contents, c"  uintptr_t ".as_ptr()), &raw const address_getter),
        c"() const;\n".as_ptr(),
    );
    print_str(
        print_string(
            print_str(print_string(print_str(cc_contents, c"\nuintptr_t Tq".as_ptr()), class_name), c"::".as_ptr()),
            &raw const address_getter,
        ),
        c"() const {\n".as_ptr(),
    );
    print_str(
        basic_ostream::shl_usize(
            print_str(cc_contents, c"  return address_ - i::kHeapObjectTag + ".as_ptr()),
            *optional::<usize>::deref(&raw const (*field).offset),
        ),
        c";\n".as_ptr(),
    );
    print_str(cc_contents, c"}\n".as_ptr());
}

/// Emits a function to get the value of a field, or the value from an indexed
/// position within an array field, based on the member variable {address},
/// which is a tagged pointer, and the parameter {accessor}, a function pointer
/// that allows for fetching memory from the debuggee. The returned result
/// includes both a "validity", indicating whether the memory could be fetched,
/// and the fetched value. If the field contains tagged data, then these
/// functions call ensure_decompressed to expand compressed data. Example:
///
/// Value<uintptr_t> TqMap::get_prototype_value(d::MemoryAccessor accessor) const {
///   i::Tagged_t value{};
///   d::MemoryAccessResult validity = accessor(
///       get_prototype_address(),
///       reinterpret_cast<uint8_t*>(&value),
///       sizeof(value));
///   return {validity, ensure_decompressed(value, address)};
/// }
///
/// For array fields, an offset parameter is included. Example:
///
/// Value<uintptr_t> TqFixedArray::get_objects_value(d::MemoryAccessor accessor,
///                                                size_t offset) const {
///   i::Tagged_t value{};
///   d::MemoryAccessResult validity = accessor(
///       get_objects_address() + offset * sizeof(value),
///       reinterpret_cast<uint8_t*>(&value),
///       sizeof(value));
///   return {validity, ensure_decompressed(value, address)};
/// }
pub unsafe fn generate_field_value_accessor(
    field: *const Field,
    class_name: *const basic_string<i8>,
    h_contents: *mut basic_ostream,
    cc_contents: *mut basic_ostream,
) {
    // Currently not implemented for struct fields.
    if Type::struct_supertype((*field).name_and_type.type_).to_bool() {
        return;
    }
    rt::local!(debug_field_type, DebugFieldType);
    DebugFieldType::construct(debug_field_type, field);
    let _debug_field_type = rt::guard(debug_field_type);
    let mut address_getter = rt::room!(basic_string<i8>);
    DebugFieldType::get_address_getter(&raw mut address_getter, debug_field_type);
    let _address_getter = rt::guard(&raw mut address_getter);
    let mut field_getter = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        add_move_str(
            &raw mut field_getter,
            {
                add_str_move(t_2.p(), c"Get".as_ptr(), {
                    camelify_string(t.p(), &raw const (*field).name_and_type.name);
                    t.live()
                });
                t_2.live()
            },
            c"Value".as_ptr(),
        );
    }
    let _field_getter = rt::guard(&raw mut field_getter);
    rt::local!(index_param, basic_string<i8>);
    <basic_string<i8>>::construct(index_param);
    let _index_param = rt::guard(index_param);
    rt::local!(index_offset, basic_string<i8>);
    <basic_string<i8>>::construct(index_offset);
    let _index_offset = rt::guard(index_offset);
    if optional::<ClassFieldIndexInfo>::to_bool_2(&raw const (*field).index) {
        <basic_string<i8>>::assign_str_2(index_param, c", size_t offset".as_ptr());
        <basic_string<i8>>::assign_str_2(index_offset, c" + offset * sizeof(value)".as_ptr());
    }
    let mut field_value_type = rt::room!(basic_string<i8>);
    rt::ok!(DebugFieldType::get_value_type(&raw mut field_value_type, debug_field_type, TypeStorage::Uncompressed));
    let _field_value_type = rt::guard(&raw mut field_value_type);
    print_str(
        print_string(
            print_str(
                print_string(
                    print_str(
                        print_string(print_str(h_contents, c"  Value<".as_ptr()), &raw const field_value_type),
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
    print_str(
        print_string(
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(print_str(cc_contents, c"\nValue<".as_ptr()), &raw const field_value_type),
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
        rt::temp!(t, basic_string<i8>);
        print_str(
            print_string(print_str(cc_contents, c"  ".as_ptr()), {
                rt::ok!(DebugFieldType::get_value_type(t.p(), debug_field_type, TypeStorage::AsStoredInHeap));
                t.live()
            }),
            c" value{};\n".as_ptr(),
        );
    }
    print_str(
        print_string(
            print_str(
                print_string(
                    print_str(cc_contents, c"  d::MemoryAccessResult validity = accessor(".as_ptr()),
                    &raw const address_getter,
                ),
                c"()".as_ptr(),
            ),
            index_offset,
        ),
        c", reinterpret_cast<uint8_t*>(&value), sizeof(value));\n".as_ptr(),
    );
    print_str(
        print_str(
            print_str(cc_contents, c"  return {validity, ".as_ptr()),
            if rt::ok!(DebugFieldType::is_tagged(debug_field_type)) {
                c"EnsureDecompressed(value, address_)".as_ptr()
            } else {
                c"value".as_ptr()
            },
        ),
        c"};\n".as_ptr(),
    );
    print_str(cc_contents, c"}\n".as_ptr());
}

/// Emits a portion of the member function get_properties that is responsible for
/// adding data about the current field to a result vector called "result".
/// Example output:
///
/// std::vector<std::unique_ptr<StructProperty>> prototype_struct_field_list;
/// result.push_back(std::make_unique<ObjectProperty>(
///     "prototype",                                     // Field name
///     "v8::internal::HeapObject",                      // Field type
///     "v8::internal::HeapObject",                      // Decompressed type
///     get_prototype_address(),                           // Field address
///     1,                                               // Number of values
///     8,                                               // Size of value
///     std::move(prototype_struct_field_list),          // Struct fields
///     d::PropertyKind::Single));                      // Field kind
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
///     TqDebugFieldSliceDescriptorArrayDescriptors(accessor, address);
/// if (indexed_field_slice_descriptors.validity == d::MemoryAccessResult::Ok) {
///   result.push_back(std::make_unique<ObjectProperty>(
///     "descriptors",                                 // Field name
///     "",                                            // Field type
///     "",                                            // Decompressed type
///     address - i::HEAP_OBJECT_TAG +
///     std::get<1>(indexed_field_slice_descriptors.value), // Field address
///     std::get<2>(indexed_field_slice_descriptors.value), // Number of values
///     12,                                            // Size of value
///     std::move(descriptors_struct_field_list),      // Struct fields
///     get_array_kind(indexed_field_slice_descriptors.validity)));  // Field kind
/// }
pub unsafe fn generate_get_props_chunk_for_field(
    field: *const Field,
    get_props_impl: *mut basic_ostream,
    class_name: *mut basic_string<i8>,
) {
    rt::local!(debug_field_type, DebugFieldType);
    DebugFieldType::construct(debug_field_type, field);
    let _debug_field_type = rt::guard(debug_field_type);
    // If the current field is a struct or bitfield struct, create a vector
    // describing its fields. Otherwise this vector will be empty.
    let mut struct_field_list = rt::room!(basic_string<i8>);
    add_str_string(&raw mut struct_field_list, &raw const (*field).name_and_type.name, c"_struct_field_list".as_ptr());
    let _struct_field_list = rt::guard(&raw mut struct_field_list);
    print_str(
        print_string(
            print_str(get_props_impl, c"  std::vector<std::unique_ptr<StructProperty>> ".as_ptr()),
            &raw const struct_field_list,
        ),
        c";\n".as_ptr(),
    );
    let mut range: ValueTypeFieldsRange = ValueTypeFieldsRange::new((*field).name_and_type.type_);
    let mut begin: ValueTypeFieldIterator = ValueTypeFieldsRange::begin(&raw mut range);
    let end: ValueTypeFieldIterator = rt::ok!(ValueTypeFieldsRange::end(&raw mut range));
    while begin.ne(end) {
        {
            let mut struct_field = rt::room!(ValueTypeFieldIteratorResult);
            rt::ok!(ValueTypeFieldIterator::deref(&raw mut struct_field, &raw const begin));
            let _struct_field = rt::guard(&raw mut struct_field);
            rt::local!(struct_field_type, DebugFieldType);
            DebugFieldType::construct_with_name_and_type(
                struct_field_type,
                &raw const struct_field.name_and_type,
                &raw const struct_field.pos,
            );
            let _struct_field_type = rt::guard(struct_field_type);
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            basic_ostream::shl_i32(
                                print_str(
                                    basic_ostream::shl_usize(
                                        print_str(
                                            print_string(
                                                print_str(
                                                    print_string(
                                                        print_str(
                                                            print_string(
                                                                print_str(get_props_impl, c"  ".as_ptr()),
                                                                &raw const struct_field_list,
                                                            ),
                                                            c".push_back(std::make_unique<StructProperty>(\"".as_ptr(),
                                                        ),
                                                        &raw const struct_field.name_and_type.name,
                                                    ),
                                                    c"\", ".as_ptr(),
                                                ),
                                                {
                                                    rt::ok!(DebugFieldType::get_type_string(
                                                        t.p(),
                                                        struct_field_type,
                                                        TypeStorage::AsStoredInHeap
                                                    ));
                                                    t.live()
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
        ValueTypeFieldIterator::inc(&raw mut begin);
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::assign_move(&raw mut struct_field_list, {
            add_move_str(
                t_2.p(),
                {
                    add_str(t.p(), c"std::move(".as_ptr(), &raw const struct_field_list);
                    t.live()
                },
                c")".as_ptr(),
            );
            t_2.live()
        });
    }
    // The number of values and property kind for non-indexed properties:
    rt::local!(count_value, basic_string<i8>);
    <basic_string<i8>>::construct_with_s(count_value, c"1".as_ptr(), rt::zeroed!(allocator<i8>));
    let _count_value = rt::guard(count_value);
    rt::local!(property_kind, basic_string<i8>);
    <basic_string<i8>>::construct_with_s(
        property_kind,
        c"d::PropertyKind::kSingle".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    let _property_kind = rt::guard(property_kind);
    // If the field is indexed, emit a fetch of the array length, and change
    // count_value and property_kind to be the correct values for an array.
    if optional::<ClassFieldIndexInfo>::to_bool_2(&raw const (*field).index) {
        let mut indexed_field_slice = rt::room!(basic_string<i8>);
        add_str(&raw mut indexed_field_slice, c"indexed_field_slice_".as_ptr(), &raw const (*field).name_and_type.name);
        let _indexed_field_slice = rt::guard(&raw mut indexed_field_slice);
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(
                    print_string(
                        print_str(
                            print_str(
                                print_string(
                                    print_str(get_props_impl, c"  auto ".as_ptr()),
                                    &raw const indexed_field_slice,
                                ),
                                c" = ".as_ptr(),
                            ),
                            c"TqDebugFieldSlice".as_ptr(),
                        ),
                        class_name,
                    ),
                    {
                        camelify_string(t.p(), &raw const (*field).name_and_type.name);
                        t.live()
                    },
                ),
                c"(accessor, address_);\n".as_ptr(),
            );
        }
        let mut validity = rt::room!(basic_string<i8>);
        add_str_string(&raw mut validity, &raw const indexed_field_slice, c".validity".as_ptr());
        let _validity = rt::guard(&raw mut validity);
        let mut value = rt::room!(basic_string<i8>);
        add_str_string(&raw mut value, &raw const indexed_field_slice, c".value".as_ptr());
        let _value = rt::guard(&raw mut value);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::assign_move(property_kind, {
                add_move_str(
                    t_2.p(),
                    {
                        add_str(t.p(), c"GetArrayKind(".as_ptr(), &raw const validity);
                        t.live()
                    },
                    c")".as_ptr(),
                );
                t_2.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(print_str(print_string(print_str(print_string(print_str(basic_ostream::shl_usize(print_str(print_str(print_string(print_str(print_str(print_string(print_str(print_str(print_string(print_str(print_string(print_str(print_str(print_string(print_str(get_props_impl, c"  if (".as_ptr()), &raw const validity), c" == d::MemoryAccessResult::kOk) {\n".as_ptr()), c"    result.push_back(std::make_unique<ObjectProperty>(\"".as_ptr()), &raw const (*field).name_and_type.name), c"\", ".as_ptr()), {
                rt::ok!(DebugFieldType::get_type_string(t.p(), debug_field_type, TypeStorage::AsStoredInHeap));
                t.live()
            }), c", ".as_ptr()), c"address_ - i::kHeapObjectTag + std::get<1>(".as_ptr()), &raw const value), c"), ".as_ptr()), c"std::get<2>(".as_ptr()), &raw const value), c")".as_ptr()), c", ".as_ptr()), rt::ok!(DebugFieldType::get_size(debug_field_type))), c", ".as_ptr()), &raw const struct_field_list), c", ".as_ptr()), property_kind), c"));\n".as_ptr()), c"  }\n".as_ptr());
        }
        return;
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        print_str(print_string(print_str(print_string(print_str(basic_ostream::shl_usize(print_str(print_string(print_str(print_string(print_str(print_string(print_str(print_string(print_str(get_props_impl, c"  result.push_back(std::make_unique<ObjectProperty>(\"".as_ptr()), &raw const (*field).name_and_type.name), c"\", ".as_ptr()), {
            rt::ok!(DebugFieldType::get_type_string(t.p(), debug_field_type, TypeStorage::AsStoredInHeap));
            t.live()
        }), c", ".as_ptr()), {
            DebugFieldType::get_address_getter(t_2.p(), debug_field_type);
            t_2.live()
        }), c"(), ".as_ptr()), count_value), c", ".as_ptr()), rt::ok!(DebugFieldType::get_size(debug_field_type))), c", ".as_ptr()), &raw const struct_field_list), c", ".as_ptr()), property_kind), c"));\n".as_ptr());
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
///   std::vector<std::unique_ptr<ObjectProperty>> get_properties(
///       d::MemoryAccessor accessor) const override;
///
///   // Returns the name of this class, "v8::internal::Foo".
///   const char* GetName() const override;
///
///   // Visitor pattern; implementation just calls visitor->VisitFoo(this).
///   void Visit(TqObjectVisitor* visitor) const override;
///
///   // Returns whether Foo is a superclass of the other object's type.
///   bool is_superclass_of(const TqObject* other) const override;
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
pub unsafe fn generate_class_debug_reader(
    type_: *const ClassType,
    h_contents: *mut basic_ostream,
    cc_contents: *mut basic_ostream,
    visitor: *mut basic_ostream,
    done: *mut UnorderedSetClassType,
) {
    // Make sure each class only gets generated once.
    if !UnorderedSetClassType::insert_class_type(done, &mut { type_ }).second {
        return;
    }
    let super_type: *const ClassType = ClassType::get_super_class(type_);
    // We must emit the classes in dependency order. If the super class hasn't
    // been emitted yet, go handle it first.
    if !super_type.is_null() {
        rt::ok!(generate_class_debug_reader(super_type, h_contents, cc_contents, visitor, done));
    }
    // Classes with undefined layout don't grant any particular value here and may
    // not correspond with actual C++ classes, so skip them.
    if ClassType::has_undefined_layout(type_) {
        return;
    }
    rt::local!(name, basic_string<i8>);
    <basic_string<i8>>::construct_copy(name, AggregateType::name(type_ as *const AggregateType));
    let _name = rt::guard(name);
    let mut super_name = rt::room!(basic_string<i8>);
    if super_type.is_null() {
        <basic_string<i8>>::construct_with_s(&raw mut super_name, c"Object".as_ptr(), rt::zeroed!(allocator<i8>));
    } else {
        <basic_string<i8>>::construct_copy(
            &raw mut super_name,
            AggregateType::name(super_type as *const AggregateType),
        );
    }
    let _super_name = rt::guard(&raw mut super_name);
    print_str(
        print_string(
            print_str(print_string(print_str(h_contents, c"\nclass Tq".as_ptr()), name), c" : public Tq".as_ptr()),
            &raw const super_name,
        ),
        c" {\n".as_ptr(),
    );
    print_str(h_contents, c" public:\n".as_ptr());
    print_str(
        print_string(
            print_str(
                print_string(print_str(h_contents, c"  inline Tq".as_ptr()), name),
                c"(uintptr_t address) : Tq".as_ptr(),
            ),
            &raw const super_name,
        ),
        c"(address) {}\n".as_ptr(),
    );
    print_str(h_contents, TQ_OBJECT_OVERRIDE_DECLS.p() as *const i8);
    print_str(
        print_string(print_str(cc_contents, c"\nconst char* Tq".as_ptr()), name),
        c"::GetName() const {\n".as_ptr(),
    );
    print_str(print_string(print_str(cc_contents, c"  return \"v8::internal::".as_ptr()), name), c"\";\n".as_ptr());
    print_str(cc_contents, c"}\n".as_ptr());
    print_str(
        print_string(print_str(cc_contents, c"\nvoid Tq".as_ptr()), name),
        c"::Visit(TqObjectVisitor* visitor) const {\n".as_ptr(),
    );
    print_str(print_string(print_str(cc_contents, c"  visitor->Visit".as_ptr()), name), c"(this);\n".as_ptr());
    print_str(cc_contents, c"}\n".as_ptr());
    print_str(
        print_string(print_str(cc_contents, c"\nbool Tq".as_ptr()), name),
        c"::IsSuperclassOf(const TqObject* other) const {\n".as_ptr(),
    );
    print_str(
        print_string(
            print_str(cc_contents, c"  return GetName() != other->GetName() && dynamic_cast<const Tq".as_ptr()),
            name,
        ),
        c"*>(other) != nullptr;\n".as_ptr(),
    );
    print_str(cc_contents, c"}\n".as_ptr());
    // By default, the visitor method for this class just calls the visitor method
    // for this class's parent. This allows custom visitors to only override a few
    // classes they care about without needing to know about the entire hierarchy.
    print_str(
        print_string(
            print_str(print_string(print_str(visitor, c"  virtual void Visit".as_ptr()), name), c"(const Tq".as_ptr()),
            name,
        ),
        c"* object) {\n".as_ptr(),
    );
    print_str(print_string(print_str(visitor, c"    Visit".as_ptr()), &raw const super_name), c"(object);\n".as_ptr());
    print_str(visitor, c"  }\n".as_ptr());
    rt::local!(get_props_impl, basic_stringstream);
    basic_stringstream::construct(get_props_impl);
    let _get_props_impl = rt::guard(get_props_impl);
    let range: *const VectorField = rt::ok!(AggregateType::fields(type_ as *const AggregateType));
    for field in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
        if (*field).name_and_type.type_ == rt::ok!(TypeOracle::get_void_type()) {
            continue;
        }
        if (*field).offset.base.base.base.base.base.has_value() {
            generate_field_address_accessor(field, name, h_contents, cc_contents);
            rt::ok!(generate_field_value_accessor(field, name, h_contents, cc_contents));
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(generate_get_props_chunk_for_field(
                field,
                (get_props_impl as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                {
                    <basic_string<i8>>::construct_copy(t.p(), name);
                    t.live()
                }
            ));
        }
    }
    print_str(h_contents, c"};\n".as_ptr());
    print_str(
        print_string(print_str(cc_contents, c"\nstd::vector<std::unique_ptr<ObjectProperty>> Tq".as_ptr()), name),
        c"::GetProperties(d::MemoryAccessor accessor) const {\n".as_ptr(),
    );
    // Start by getting the fields from the parent class.
    print_str(
        print_string(
            print_str(cc_contents, c"  std::vector<std::unique_ptr<ObjectProperty>> result = Tq".as_ptr()),
            &raw const super_name,
        ),
        c"::GetProperties(accessor);\n".as_ptr(),
    );
    // Then add the fields from this class.
    {
        rt::temp!(t, basic_string<i8>);
        print_string(cc_contents, {
            basic_stringstream::str(t.p(), get_props_impl);
            t.live()
        });
    }
    print_str(cc_contents, c"  return result;\n".as_ptr());
    print_str(cc_contents, c"}\n".as_ptr());
}

impl ImplementationVisitor {
    pub unsafe fn generate_class_debug_readers(this: *mut Self, output_directory: *const basic_string<i8>) {
        rt::local!(file_name, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(file_name, c"class-debug-readers".as_ptr(), rt::zeroed!(allocator<i8>));
        let _file_name = rt::guard(file_name);
        rt::local!(h_contents, basic_stringstream);
        basic_stringstream::construct(h_contents);
        let _h_contents = rt::guard(h_contents);
        rt::local!(cc_contents, basic_stringstream);
        basic_stringstream::construct(cc_contents);
        let _cc_contents = rt::guard(cc_contents);
        print_str(
            (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"// Provides the ability to read object properties in\n".as_ptr(),
        );
        print_str(
            (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"// postmortem or remote scenarios, where the debuggee's\n".as_ptr(),
        );
        print_str(
            (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"// memory is not part of the current process's address\n".as_ptr(),
        );
        print_str(
            (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"// space and must be read using a callback function.\n\n".as_ptr(),
        );
        {
            rt::local!(include_guard, IncludeGuardScope);
            {
                rt::temp!(t, basic_string<i8>);
                IncludeGuardScope::construct(
                    include_guard,
                    (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    {
                        add_str_string(t.p(), file_name, c".h".as_ptr());
                        t.live()
                    },
                );
            }
            let _include_guard = rt::guard(include_guard);
            print_str(
                (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#include <cstdint>\n".as_ptr(),
            );
            print_str(
                (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#include <vector>\n\n".as_ptr(),
            );
            {
                let range: *const SetCppInclude = GlobalContext::cpp_includes();
                let mut begin: TreeConstIteratorCppInclude = SetCppInclude::begin_const(range);
                let end: TreeConstIteratorCppInclude = SetCppInclude::end_const(range);
                while ne_tree_const_iterator::<CppInclude, __tree_node<CppInclude, CppInclude>>(begin, end) {
                    let include: *const CppInclude = TreeConstIteratorCppInclude::deref::<CppInclude>(&raw const begin);
                    if CppInclude::csa_selected(include) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            print_str(
                                print_string(
                                    print_str(
                                        (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        c"#include ".as_ptr(),
                                    ),
                                    {
                                        string_literal_quote(t.p(), &raw const (*include).include_path);
                                        t.live()
                                    },
                                ),
                                c"\n".as_ptr(),
                            );
                        }
                    }
                    TreeConstIteratorCppInclude::inc(&raw mut begin);
                }
            }
            print_str(
                (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\n#include \"tools/debug_helper/debug-helper-internal.h\"\n\n".as_ptr(),
            );
            let wingdi_workaround: *const i8 =
                c"// Unset a wingdi.h macro that causes conflicts.\n#ifdef GetBValue\n#undef GetBValue\n#endif\n\n"
                    .as_ptr();
            print_str(
                (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                wingdi_workaround,
            );
            print_str(
                print_string(
                    print_str(
                        (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"#include \"torque-generated/".as_ptr(),
                    ),
                    file_name,
                ),
                c".h\"\n\n".as_ptr(),
            );
            print_str(
                (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#include \"src/objects/all-objects-inl.h\"\n".as_ptr(),
            );
            print_str(
                (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#include \"torque-generated/debug-macros.h\"\n\n".as_ptr(),
            );
            print_str(
                (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                wingdi_workaround,
            );
            print_str(
                (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"namespace i = v8::internal;\n\n".as_ptr(),
            );
            rt::local!(h_namespaces, NamespaceScope);
            {
                rt::temp!(t, [basic_string<i8>; 3]);
                NamespaceScope::construct(
                    h_namespaces,
                    (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(a, c"v8".as_ptr(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"internal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    c"debug_helper_internal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t.live()
                        } as *const basic_string<i8>,
                        __size: 3,
                    },
                );
            }
            let _h_namespaces = rt::guard(h_namespaces);
            rt::local!(cc_namespaces, NamespaceScope);
            {
                rt::temp!(t, [basic_string<i8>; 3]);
                NamespaceScope::construct(
                    cc_namespaces,
                    (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(a, c"v8".as_ptr(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"internal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    c"debug_helper_internal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t.live()
                        } as *const basic_string<i8>,
                        __size: 3,
                    },
                );
            }
            let _cc_namespaces = rt::guard(cc_namespaces);
            rt::local!(visitor, basic_stringstream);
            basic_stringstream::construct(visitor);
            let _visitor = rt::guard(visitor);
            print_str(
                (visitor as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\nclass TqObjectVisitor {\n".as_ptr(),
            );
            print_str(
                (visitor as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c" public:\n".as_ptr(),
            );
            print_str(
                (visitor as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"  virtual void VisitObject(const TqObject* object) {}\n".as_ptr(),
            );
            rt::scoped!(UnorderedSetClassType, done = UnorderedSetClassType::new());
            {
                rt::local!(range, VectorClassType);
                TypeOracle::get_classes(range);
                let _range = rt::guard(range);
                for type_ in rt::values(VectorClassType::begin(range).__i, VectorClassType::end(range).__i) {
                    rt::ok!(generate_class_debug_reader(
                        type_,
                        (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        (visitor as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        &raw mut done
                    ));
                }
            }
            print_str(
                (visitor as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"};\n".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                print_string(
                    (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    {
                        basic_stringstream::str(t.p(), visitor);
                        t.live()
                    },
                );
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            Self::write_file(
                this,
                {
                    add_move_str(
                        t_3.p(),
                        {
                            add_move(
                                t_2.p(),
                                {
                                    add_str_string(t.p(), output_directory, c"/".as_ptr());
                                    t.live()
                                },
                                file_name,
                            );
                            t_2.live()
                        },
                        c".h".as_ptr(),
                    );
                    t_3.live()
                },
                {
                    basic_stringstream::str(t_4.p(), h_contents);
                    t_4.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            Self::write_file(
                this,
                {
                    add_move_str(
                        t_3.p(),
                        {
                            add_move(
                                t_2.p(),
                                {
                                    add_str_string(t.p(), output_directory, c"/".as_ptr());
                                    t.live()
                                },
                                file_name,
                            );
                            t_2.live()
                        },
                        c".cc".as_ptr(),
                    );
                    t_3.live()
                },
                {
                    basic_stringstream::str(t_4.p(), cc_contents);
                    t_4.live()
                },
            );
        }
    }
}
