use crate::puter::PuterError;

pub struct Memory {
    items: Vec<i32>,
}

impl Memory {
    pub fn set_value_at(&mut self, pos: usize, val: i32) -> Result<(), PuterError> {
        let mem_val = self
            .items
            .get_mut(pos)
            .ok_or(PuterError::NoValueAtMemoryIndex(pos))?;
        *mem_val = val;
        Ok(())
    }

    pub fn read_value_at(&self, index: usize) -> Result<i32, PuterError> {
        Ok(self
            .items
            .get(index)
            .copied()
            .ok_or(PuterError::NoValuesAtMemoryRange))?
    }

    pub fn read_values_at(&self, begin: usize, end: usize) -> Result<Vec<i32>, PuterError> {
        Ok((begin..end)
            .into_iter()
            .map(|i| self.items.get(i).copied())
            .collect::<Option<_>>()
            .ok_or(PuterError::NoValuesAtMemoryRange))?
    }
}
