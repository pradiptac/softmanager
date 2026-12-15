/** PUT a File with upload progress via XHR (fetch has no upload progress). */

export type UploadProgress = {
  loaded: number
  total: number
  percent: number
}

export function putFileWithProgress(
  url: string,
  file: File,
  headers: Record<string, string>,
  onProgress: (p: UploadProgress) => void,
): Promise<Response> {
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest()
    xhr.open('PUT', url)
    for (const [k, v] of Object.entries(headers)) {
      xhr.setRequestHeader(k, v)
    }
    xhr.upload.onprogress = (ev) => {
      if (!ev.lengthComputable && file.size <= 0) return
      const total = ev.lengthComputable ? ev.total : file.size
      const loaded = ev.loaded
      const percent = total > 0 ? Math.min(100, Math.round((loaded / total) * 100)) : 0
      onProgress({ loaded, total, percent })
    }
    xhr.onload = () => {
      const ok = xhr.status >= 200 && xhr.status < 300
      onProgress({ loaded: file.size, total: file.size, percent: 100 })
      resolve(
        new Response(xhr.responseText || null, {
          status: xhr.status,
          statusText: xhr.statusText,
        }),
      )
      if (!ok) {
        /* caller checks response.ok */
      }
    }
    xhr.onerror = () => reject(new Error('Network error during upload'))
    xhr.onabort = () => reject(new Error('Upload aborted'))
    xhr.send(file)
  })
}

export function formatBytes(n: number): string {
  if (!Number.isFinite(n) || n < 0) return '—'
  if (n < 1024) return `${n} B`
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`
  if (n < 1024 * 1024 * 1024) return `${(n / (1024 * 1024)).toFixed(1)} MB`
  return `${(n / (1024 * 1024 * 1024)).toFixed(2)} GB`
}
