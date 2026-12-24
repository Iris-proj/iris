use super::*;

impl IrisEngine {
    pub(super) fn read_byte(&mut self) -> Result<u8, EngineError> {
        let frame = self.current_frame_mut()?;
        let bytecode = frame.function.bytecode.as_ref().ok_or(EngineError::InvalidOperand("Bytecode not found".to_string()))?;
        if frame.ip >= bytecode.len() {
            return Err(EngineError::InvalidOperand("Instruction pointer out of bounds".to_string()));
        }
        let byte = bytecode[frame.ip];
        frame.ip += 1;
        Ok(byte)
    }

    pub(super) fn read_u16(&mut self) -> Result<u16, EngineError> {
        let byte1 = self.read_byte()?;
        let byte2 = self.read_byte()?;
        Ok(u16::from_be_bytes([byte1, byte2]))
    }

    #[allow(dead_code)]
    pub(super) fn read_u32(&mut self) -> Result<u32, EngineError> {
        let byte1 = self.read_byte()?;
        let byte2 = self.read_byte()?;
        let byte3 = self.read_byte()?;
        let byte4 = self.read_byte()?;
        Ok(((byte1 as u32) << 24) | ((byte2 as u32) << 16) | ((byte3 as u32) << 8) | (byte4 as u32))
    }

    pub(super) fn read_i8(&mut self) -> Result<i8, EngineError> {
        self.read_byte().map(|b| b as i8)
    }

    pub(super) fn read_i16(&mut self) -> Result<i16, EngineError> {
        let byte1 = self.read_byte()?;
        let byte2 = self.read_byte()?;
        Ok(i16::from_be_bytes([byte1, byte2]))
    }

    pub(super) fn read_i32(&mut self) -> Result<i32, EngineError> {
        let bytes = [
            self.read_byte()?, self.read_byte()?, self.read_byte()?, self.read_byte()?,
        ];
        Ok(i32::from_be_bytes(bytes))
    }

    pub(super) fn read_i64(&mut self) -> Result<i64, EngineError> {
        let bytes = [
            self.read_byte()?, self.read_byte()?, self.read_byte()?, self.read_byte()?,
            self.read_byte()?, self.read_byte()?, self.read_byte()?, self.read_byte()?,
        ];
        Ok(i64::from_be_bytes(bytes))
    }

    pub(super) fn read_f32(&mut self) -> Result<f32, EngineError> {
        let bytes = [
            self.read_byte()?, self.read_byte()?, self.read_byte()?, self.read_byte()?,
        ];
        Ok(f32::from_be_bytes(bytes))
    }

    pub(super) fn read_f64(&mut self) -> Result<f64, EngineError> {
        let bytes = [
            self.read_byte()?, self.read_byte()?, self.read_byte()?, self.read_byte()?,
            self.read_byte()?, self.read_byte()?, self.read_byte()?, self.read_byte()?,
        ];
        Ok(f64::from_be_bytes(bytes))
    }

    pub(super) fn read_constant8(&mut self) -> Result<Value, EngineError> {
        let const_index = self.read_byte()? as usize;
        let frame = self.current_frame()?;
        frame.function.constants().get(const_index).cloned().ok_or(EngineError::InvalidOperand(format!("Constant at index {} not found", const_index)))
    }

    pub(super) fn read_constant16(&mut self) -> Result<Value, EngineError> {
        let const_index = self.read_u16()? as usize;
        let frame = self.current_frame()?;
        frame.function.constants().get(const_index).cloned().ok_or(EngineError::InvalidOperand(format!("Constant at index {} not found", const_index)))
    }

}
