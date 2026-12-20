// Copyright 2016 The RE2 Authors.  All Rights Reserved.
// Copyright 2023 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/bitmap256.cc, third_party/re2/src/re2/bitmap256.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bitmap256 {
    pub words: [usize; 4],
}

impl Bitmap256 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { words: rt::room!([usize; 4]) };
        Self::clear(&raw mut this);
        this
    }

    /// Clears all of the bits.
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        rt::memset_inline(
            &raw mut (*this).words as *mut rt::c_void,
            0i32,
            rt::len(&raw const (*this).words) * size_of::<usize>(),
        );
    }

    /// Tests the bit with index c.
    #[inline]
    pub unsafe fn test(this: *const Self, c: i32) -> bool {
        (*(&raw const (*this).words as *const usize).offset((c / 64) as isize) & 1usize.wrapping_shl((c % 64) as u32))
            != 0
    }

    /// Sets the bit with index c.
    #[inline]
    pub unsafe fn set(this: *mut Self, c: i32) {
        *(&raw mut (*this).words as *mut usize).offset((c / 64) as isize) |= 1usize.wrapping_shl((c % 64) as u32);
    }

    /// Finds the least significant non-zero bit in n.
    #[inline]
    pub unsafe fn find_lsb_set(n: usize) -> i32 { rt::ctzll(n as u64) }

    /// Finds the next non-zero bit with index >= c.
    /// Returns -1 if no such bit exists.
    pub unsafe fn find_next_set_bit(this: *const Self, c: i32) -> i32 {
        // Check the word that contains the bit. Mask out any lower bits.
        let mut i = c / 64;
        let word =
            *(&raw const (*this).words as *const usize).offset(i as isize) & (!0usize).wrapping_shl((c % 64) as u32);
        if word != 0 {
            return i.wrapping_mul(64).wrapping_add(Self::find_lsb_set(word));
        }
        // Check any following words.
        i = i.wrapping_add(1);
        'case: {
            'case2: {
                'case3: {
                    match i {
                        1 => {}
                        2 => break 'case3,
                        3 => break 'case2,
                        _ => break 'case,
                    }
                    if (*this).words[1] != 0 {
                        return (1i32 * 64).wrapping_add(Self::find_lsb_set((*this).words[1]));
                    }
                }
                if (*this).words[2] != 0 {
                    return (2i32 * 64).wrapping_add(Self::find_lsb_set((*this).words[2]));
                }
            }
            if (*this).words[3] != 0 {
                return (3i32 * 64).wrapping_add(Self::find_lsb_set((*this).words[3]));
            }
        }
        -1
    }
}
