//! Upstream `rendering/blaze3d/ReadOnlyBuffer.java`: read-only GPU buffer;
//! its data can only change if the buffers are recreated.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use crate::better_clouds_static;
use crate::rendering::blaze3d::renderpearl::{self, ByteBuffer, GpuBuffer};

pub struct ReadOnlyBuffer {
    name: String,
    gpu_buffer: Option<GpuBuffer>,
}

impl ReadOnlyBuffer {
    /// Upstream `ReadOnlyBuffer(String name)`.
    pub fn new(name: &str) -> ReadOnlyBuffer {
        ReadOnlyBuffer {
            name: format!("{}:{}", better_clouds_static::MODID, name),
            gpu_buffer: None,
        }
    }

    /// Upstream `recreate(int capacity, int usage, Consumer<ByteBuffer> bufferFiller)`.
    pub fn recreate(
        &mut self,
        capacity: usize,
        usage: u32,
        buffer_filler: &mut dyn FnMut(&mut ByteBuffer),
    ) {
        self.close();
        let mut buf = ByteBuffer::allocate_direct(capacity);
        buffer_filler(&mut buf);
        buf.flip();
        self.gpu_buffer =
            Some(renderpearl::create_buffer_from_data(self.name.clone(), usage, &buf));
    }

    /// Upstream `size()`.
    pub fn size(&self) -> i64 {
        match &self.gpu_buffer {
            Some(b) => b.size,
            None => 0,
        }
    }

    /// Upstream `gpuBuffer()`.
    pub fn gpu_buffer(&self) -> Option<&GpuBuffer> {
        self.gpu_buffer.as_ref()
    }

    /// Upstream `close()`.
    pub fn close(&mut self) {
        if let Some(b) = &self.gpu_buffer {
            b.close();
        }
        self.gpu_buffer = None;
    }
}
