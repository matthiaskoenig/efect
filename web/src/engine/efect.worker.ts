// The worker of the analysis: the efect module with its samples and workflows. A test of a
// large sample takes seconds, which the thread of the page must not spend.

import { type Efect, load } from "efect-core";
import efectUrl from "efect-core/efect.wasm?url";

import { type EfectAnswer, type EfectRequest, reason } from "./messages";

let efect: Promise<Efect> | undefined;

self.onmessage = async (event: MessageEvent<EfectRequest>) => {
  const { id, request, data } = event.data;
  let answer: EfectAnswer;
  try {
    efect ??= load(new URL(efectUrl, self.location.href));
    answer = { id, ok: (await efect).request(request, data) };
  } catch (error) {
    answer = { id, error: reason(error) };
  }
  self.postMessage(answer);
};
