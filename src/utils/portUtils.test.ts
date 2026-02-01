import { describe, it, expect } from 'vitest';
import {
  getTypeClass,
  getDangerClass,
  getDangerLabel,
  filterPorts,
  sortPorts,
  countByType,
} from './portUtils';
import type { PortInfo } from '../types';

// Create a helper function for mock port
function createMockPort(overrides: Partial<PortInfo> = {}): PortInfo {
  return {
    port: 3000,
    pid: 1234,
    process_name: 'node.exe',
    process_type: 'Development',
    address: '127.0.0.1',
    user: 'USER',
    protocol: 'TCP',
    state: 'LISTENING',
    is_container: false,
    is_dangerous: false,
    danger_level: 0,
    is_protected: false,
    ...overrides,
  };
}

describe('portUtils', () => {
  describe('getTypeClass', () => {
    it('should return correct class for known types', () => {
      expect(getTypeClass('Development')).toBe('development');
      expect(getTypeClass('development')).toBe('development');
      expect(getTypeClass('System')).toBe('system');
      expect(getTypeClass('Database')).toBe('database');
      expect(getTypeClass('Web Server')).toBe('webserver');
      expect(getTypeClass('Container')).toBe('container');
    });

    it('should return "other" for unknown types', () => {
      expect(getTypeClass('Unknown')).toBe('other');
      expect(getTypeClass('')).toBe('other');
    });
  });

  describe('getDangerClass', () => {
    it('should return correct class for each danger level', () => {
      expect(getDangerClass(0)).toBe('safe');
      expect(getDangerClass(1)).toBe('caution');
      expect(getDangerClass(2)).toBe('warning');
      expect(getDangerClass(3)).toBe('critical');
    });
  });

  describe('getDangerLabel', () => {
    it('should return correct label for each danger level', () => {
      expect(getDangerLabel(0)).toBe('Safe');
      expect(getDangerLabel(1)).toBe('Caution');
      expect(getDangerLabel(2)).toBe('Warning');
      expect(getDangerLabel(3)).toBe('Critical');
    });
  });

  describe('filterPorts', () => {
    const mockPorts: PortInfo[] = [
      createMockPort({ port: 3000, process_name: 'node.exe', process_type: 'Development', is_dangerous: false }),
      createMockPort({ port: 22, process_name: 'sshd.exe', process_type: 'System', is_dangerous: true, danger_level: 2 }),
      createMockPort({ port: 3306, process_name: 'mysqld.exe', process_type: 'Database', is_dangerous: true, danger_level: 2 }),
    ];

    it('should return all ports when no filter is applied', () => {
      const result = filterPorts(mockPorts, {});
      expect(result).toHaveLength(3);
    });

    it('should filter by search term (port number)', () => {
      const result = filterPorts(mockPorts, { search: '3000' });
      expect(result).toHaveLength(1);
      expect(result[0].port).toBe(3000);
    });

    it('should filter by search term (process name)', () => {
      const result = filterPorts(mockPorts, { search: 'node' });
      expect(result).toHaveLength(1);
      expect(result[0].process_name).toBe('node.exe');
    });

    it('should filter by dangerous category', () => {
      const result = filterPorts(mockPorts, { category: 'dangerous' });
      expect(result).toHaveLength(2);
      expect(result.every(p => p.is_dangerous)).toBe(true);
    });

    it('should filter by process type', () => {
      const result = filterPorts(mockPorts, { processTypeFilter: 'Database' });
      expect(result).toHaveLength(1);
      expect(result[0].process_type).toBe('Database');
    });

    it('should filter by favorites', () => {
      const result = filterPorts(mockPorts, {
        category: 'favorites',
        favorites: [3000],
      });
      expect(result).toHaveLength(1);
      expect(result[0].port).toBe(3000);
    });
  });

  describe('sortPorts', () => {
    const mockPorts: PortInfo[] = [
      createMockPort({ port: 3000, process_name: 'node.exe' }),
      createMockPort({ port: 22, process_name: 'sshd.exe' }),
      createMockPort({ port: 3306, process_name: 'mysqld.exe' }),
    ];

    it('should sort by port ascending', () => {
      const result = sortPorts(mockPorts, 'port', 'asc');
      expect(result[0].port).toBe(22);
      expect(result[1].port).toBe(3000);
      expect(result[2].port).toBe(3306);
    });

    it('should sort by port descending', () => {
      const result = sortPorts(mockPorts, 'port', 'desc');
      expect(result[0].port).toBe(3306);
      expect(result[2].port).toBe(22);
    });

    it('should sort by process name', () => {
      const result = sortPorts(mockPorts, 'process', 'asc');
      expect(result[0].process_name).toBe('mysqld.exe');
      expect(result[1].process_name).toBe('node.exe');
      expect(result[2].process_name).toBe('sshd.exe');
    });
  });

  describe('countByType', () => {
    it('should count ports by process type', () => {
      const mockPorts: PortInfo[] = [
        createMockPort({ process_type: 'Development' }),
        createMockPort({ process_type: 'Development' }),
        createMockPort({ process_type: 'Database' }),
      ];
      const result = countByType(mockPorts);
      expect(result['Development']).toBe(2);
      expect(result['Database']).toBe(1);
    });

    it('should return empty object for empty array', () => {
      const result = countByType([]);
      expect(Object.keys(result)).toHaveLength(0);
    });
  });
});
