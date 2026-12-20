// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::InitializerListMachineType;
use crate::lib::optional::optional;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::lib::utility::{PairMachineTypeIntPtrT, pair};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{IntPtrT, TNode};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerCheckedNode};
use crate::src::compiler::node::Node;
use crate::src::handles::handles::Handle;
use crate::src::objects::dictionary::{GlobalDictionary, NameDictionary, NumberDictionary};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::zone::zone::Zone;
use crate::test_::cctest::test_code_stub_assembler::TestTransitionLookupResult;
use rt::offset_of;

impl CodeAssembler {
    #[inline]
    pub unsafe fn smi_constant_test_transition_lookup_result(
        this: *mut Self,
        value: TestTransitionLookupResult,
    ) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn heap_constant_no_hole_heap_object(this: *mut Self, object: Handle<HeapObject>) -> TNode<HeapObject> {
        Self::unchecked_cast_t_node::<HeapObject, HeapObject>(this, Self::untyped_heap_constant_no_hole(this, object))
    }

    #[inline]
    pub unsafe fn parameter_global_dictionary(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<GlobalDictionary> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_global_dictionary_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_name_dictionary(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<NameDictionary> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_name_dictionary_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_number_dictionary(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<NumberDictionary> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_number_dictionary_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    /// Call to a C function.
    #[inline]
    pub unsafe fn call_c_function_machine_type_pair_machine_type_pair_machine_type(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: PairMachineTypeIntPtrT,
        cargs_4: PairMachineTypeIntPtrT,
        cargs_5: PairMachineTypeIntPtrT,
        cargs_6: PairMachineTypeIntPtrT,
        cargs_7: PairMachineTypeIntPtrT,
        cargs_8: PairMachineTypeIntPtrT,
        cargs_9: PairMachineTypeIntPtrT,
        cargs_10: PairMachineTypeIntPtrT,
        cargs_11: PairMachineTypeIntPtrT,
        cargs_12: PairMachineTypeIntPtrT,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            InitializerListMachineType {
                __begin: &[
                    pair::<MachineType, *mut Node>::from_pair_t_node::<IntPtrT>(cargs),
                    pair::<MachineType, *mut Node>::from_pair_t_node::<IntPtrT>(cargs_4),
                    pair::<MachineType, *mut Node>::from_pair_t_node::<IntPtrT>(cargs_5),
                    pair::<MachineType, *mut Node>::from_pair_t_node::<IntPtrT>(cargs_6),
                    pair::<MachineType, *mut Node>::from_pair_t_node::<IntPtrT>(cargs_7),
                    pair::<MachineType, *mut Node>::from_pair_t_node::<IntPtrT>(cargs_8),
                    pair::<MachineType, *mut Node>::from_pair_t_node::<IntPtrT>(cargs_9),
                    pair::<MachineType, *mut Node>::from_pair_t_node::<IntPtrT>(cargs_10),
                    pair::<MachineType, *mut Node>::from_pair_t_node::<IntPtrT>(cargs_11),
                    pair::<MachineType, *mut Node>::from_pair_t_node::<IntPtrT>(cargs_12),
                ] as *const [pair<MachineType, *mut Node>; 10]
                    as *const pair<MachineType, *mut Node>,
                __size: 10,
            },
        )
    }
}
