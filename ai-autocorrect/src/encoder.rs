use anyhow::Result;
use byteorder::{ByteOrder, LittleEndian};
use tree_sitter::Tree;

/// Binary delta encoding for efficient MCP transmission
/// Format: [start_line:2][end_line:2][payload_len:2][payload:N]

pub fn encode_ast_delta(tree: &Tree, old_tree: Option<&Tree>) -> Result<Vec<u8>> {
    let root = tree.root_node();
    
    // For now, encode the entire tree structure
    // In future iterations, we'll implement true delta encoding
    let mut buffer = Vec::new();
    
    // Header: start_line, end_line, payload_len (6 bytes)
    let start_line = root.start_position().row as u16;
    let end_line = root.end_position().row as u16;
    
    // Encode tree structure into payload
    let payload = encode_node_structure(&root);
    let payload_len = payload.len() as u16;
    
    // Write header
    let mut header = vec![0u8; 6];
    LittleEndian::write_u16(&mut header[0..2], start_line);
    LittleEndian::write_u16(&mut header[2..4], end_line);
    LittleEndian::write_u16(&mut header[4..6], payload_len);
    
    buffer.extend_from_slice(&header);
    buffer.extend_from_slice(&payload);
    
    // If we have an old tree, we could calculate delta here
    if let Some(_old) = old_tree {
        // TODO: Implement differential encoding
        // For now, we encode the full tree
    }
    
    Ok(buffer)
}

/// Encode node structure into binary format
fn encode_node_structure(node: &tree_sitter::Node) -> Vec<u8> {
    let mut buffer = Vec::new();
    
    // Node type (kind_id as u16)
    let mut kind_buf = vec![0u8; 2];
    LittleEndian::write_u16(&mut kind_buf, node.kind_id());
    buffer.extend_from_slice(&kind_buf);
    
    // Position info (8 bytes: row, col, byte_offset)
    let mut pos_buf = vec![0u8; 8];
    LittleEndian::write_u16(&mut pos_buf[0..2], node.start_position().row as u16);
    LittleEndian::write_u16(&mut pos_buf[2..4], node.start_position().column as u16);
    LittleEndian::write_u16(&mut pos_buf[4..6], node.end_position().row as u16);
    LittleEndian::write_u16(&mut pos_buf[6..8], node.end_position().column as u16);
    buffer.extend_from_slice(&pos_buf);
    
    // Child count
    let child_count = node.child_count() as u16;
    let mut child_buf = vec![0u8; 2];
    LittleEndian::write_u16(&mut child_buf, child_count);
    buffer.extend_from_slice(&child_buf);
    
    // Recursively encode children (limited depth for now)
    if child_count > 0 && child_count < 100 {
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            // Only encode first level for efficiency
            let child_data = encode_node_basic(&child);
            buffer.extend_from_slice(&child_data);
        }
    }
    
    buffer
}

/// Encode basic node information (non-recursive)
fn encode_node_basic(node: &tree_sitter::Node) -> Vec<u8> {
    let mut buffer = Vec::new();
    
    // Kind ID
    let mut kind_buf = vec![0u8; 2];
    LittleEndian::write_u16(&mut kind_buf, node.kind_id());
    buffer.extend_from_slice(&kind_buf);
    
    // Start row and column
    let mut pos_buf = vec![0u8; 4];
    LittleEndian::write_u16(&mut pos_buf[0..2], node.start_position().row as u16);
    LittleEndian::write_u16(&mut pos_buf[2..4], node.start_position().column as u16);
    buffer.extend_from_slice(&pos_buf);
    
    buffer
}

/// Decode binary delta back to structured data (for testing/debugging)
#[allow(dead_code)]
pub fn decode_delta_header(data: &[u8]) -> Result<DeltaHeader> {
    if data.len() < 6 {
        anyhow::bail!("Invalid delta data: too short");
    }
    
    let start_line = LittleEndian::read_u16(&data[0..2]);
    let end_line = LittleEndian::read_u16(&data[2..4]);
    let payload_len = LittleEndian::read_u16(&data[4..6]);
    
    Ok(DeltaHeader {
        start_line,
        end_line,
        payload_len,
    })
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct DeltaHeader {
    pub start_line: u16,
    pub end_line: u16,
    pub payload_len: u16,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::build_ast;

    #[test]
    fn test_encode_decode_header() {
        let code = "int main() { return 0; }";
        let tree = build_ast(code).unwrap();
        let encoded = encode_ast_delta(&tree, None).unwrap();
        
        assert!(encoded.len() > 6); // At least header
        
        let header = decode_delta_header(&encoded).unwrap();
        assert_eq!(header.start_line, 0);
    }

    #[test]
    fn test_binary_encoding_efficiency() {
        let code = r#"
            int main() {
                int x = 5;
                return x;
            }
        "#;
        let tree = build_ast(code).unwrap();
        let encoded = encode_ast_delta(&tree, None).unwrap();
        
        // Binary encoding should be much smaller than source
        println!("Source size: {}, Encoded size: {}", code.len(), encoded.len());
        assert!(encoded.len() < code.len());
    }
}
