package softmanager

import (
	"encoding/json"
	"os"
	"sync"
)

// LeaseStore persists a verified signed lease for offline use.
type LeaseStore interface {
	Load() (*SignedLease, error)
	Save(lease *SignedLease) error
	Clear() error
}

type MemoryLeaseStore struct {
	mu    sync.Mutex
	lease *SignedLease
}

func NewMemoryLeaseStore() *MemoryLeaseStore {
	return &MemoryLeaseStore{}
}

func (s *MemoryLeaseStore) Load() (*SignedLease, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.lease == nil {
		return nil, nil
	}
	cp := *s.lease
	return &cp, nil
}

func (s *MemoryLeaseStore) Save(lease *SignedLease) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	cp := *lease
	s.lease = &cp
	return nil
}

func (s *MemoryLeaseStore) Clear() error {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.lease = nil
	return nil
}

type FileLeaseStore struct {
	path string
	mu   sync.Mutex
}

func NewFileLeaseStore(path string) *FileLeaseStore {
	return &FileLeaseStore{path: path}
}

func (s *FileLeaseStore) Load() (*SignedLease, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	raw, err := os.ReadFile(s.path)
	if err != nil {
		if os.IsNotExist(err) {
			return nil, nil
		}
		return nil, err
	}
	var lease SignedLease
	if err := json.Unmarshal(raw, &lease); err != nil {
		return nil, errf(ErrSerialize, err.Error())
	}
	return &lease, nil
}

func (s *FileLeaseStore) Save(lease *SignedLease) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	raw, err := json.Marshal(lease)
	if err != nil {
		return errf(ErrSerialize, err.Error())
	}
	return os.WriteFile(s.path, raw, 0o600)
}

func (s *FileLeaseStore) Clear() error {
	s.mu.Lock()
	defer s.mu.Unlock()
	err := os.Remove(s.path)
	if err != nil && !os.IsNotExist(err) {
		return err
	}
	return nil
}
