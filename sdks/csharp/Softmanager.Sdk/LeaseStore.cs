using System.Text.Json;

namespace Softmanager.Sdk;

public interface ILeaseStore
{
    SignedLease? Load();
    void Save(SignedLease lease);
    void Clear();
}

public sealed class MemoryLeaseStore : ILeaseStore
{
    SignedLease? _lease;
    public SignedLease? Load() => _lease;
    public void Save(SignedLease lease) => _lease = lease;
    public void Clear() => _lease = null;
}

public sealed class FileLeaseStore : ILeaseStore
{
    readonly string _path;
    public FileLeaseStore(string path) => _path = path;

    public SignedLease? Load()
    {
        if (!File.Exists(_path)) return null;
        var json = File.ReadAllText(_path);
        return JsonSerializer.Deserialize<SignedLease>(json);
    }

    public void Save(SignedLease lease)
    {
        var dir = Path.GetDirectoryName(_path);
        if (!string.IsNullOrEmpty(dir)) Directory.CreateDirectory(dir);
        File.WriteAllText(_path, JsonSerializer.Serialize(lease));
    }

    public void Clear()
    {
        if (File.Exists(_path)) File.Delete(_path);
    }
}
