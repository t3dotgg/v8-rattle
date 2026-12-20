// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::utility::pair;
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        cargs: pair<MachineType, TNode<IntPtrT>>,
        cargs_2: pair<MachineType, TNode<IntPtrT>>,
        cargs_3: pair<MachineType, TNode<IntPtrT>>,
        cargs_4: pair<MachineType, TNode<IntPtrT>>,
        cargs_5: pair<MachineType, TNode<IntPtrT>>,
        cargs_6: pair<MachineType, TNode<IntPtrT>>,
        cargs_7: pair<MachineType, TNode<IntPtrT>>,
        cargs_8: pair<MachineType, TNode<IntPtrT>>,
        cargs_9: pair<MachineType, TNode<IntPtrT>>,
        cargs_10: pair<MachineType, TNode<IntPtrT>>,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            initializer_list::of(&[
                pair::<MachineType, *mut Node>::from_pair_copy::<IntPtrT>(cargs),
                pair::<MachineType, *mut Node>::from_pair_copy::<IntPtrT>(cargs_2),
                pair::<MachineType, *mut Node>::from_pair_copy::<IntPtrT>(cargs_3),
                pair::<MachineType, *mut Node>::from_pair_copy::<IntPtrT>(cargs_4),
                pair::<MachineType, *mut Node>::from_pair_copy::<IntPtrT>(cargs_5),
                pair::<MachineType, *mut Node>::from_pair_copy::<IntPtrT>(cargs_6),
                pair::<MachineType, *mut Node>::from_pair_copy::<IntPtrT>(cargs_7),
                pair::<MachineType, *mut Node>::from_pair_copy::<IntPtrT>(cargs_8),
                pair::<MachineType, *mut Node>::from_pair_copy::<IntPtrT>(cargs_9),
                pair::<MachineType, *mut Node>::from_pair_copy::<IntPtrT>(cargs_10),
            ]),
        )
    }
}
