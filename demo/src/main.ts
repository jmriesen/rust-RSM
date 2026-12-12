import type { RegisterLocalProcessExtensionResult } from '@codingame/monaco-vscode-api/extensions';
import * as vscode from 'vscode';
import { configure } from './config.ts';
import { MonacoVscodeApiWrapper } from 'monaco-languageclient/vscodeApiWrapper';
import { LanguageClientWrapper } from 'monaco-languageclient/lcwrapper';
import { initLocaleLoader } from 'monaco-languageclient/vscodeApiLocales';

export const startDemo = async () => {
  const configResult = await configure(document.getElementById('monaco-editor-root') || document.body);

  const apiWrapper = new MonacoVscodeApiWrapper(configResult.vscodeApiConfig);
  await apiWrapper.start();

  const result = apiWrapper.getExtensionRegisterResult('rsm-demo') as RegisterLocalProcessExtensionResult;
  await result.setAsDefaultApi();

  const lcWrapper = new LanguageClientWrapper(configResult.languageClientConfig);
  await lcWrapper.start();
  const doc = await vscode.workspace.openTextDocument(vscode.Uri.file("/workspace/syntax/test_file_format.m"));
  vscode.window.showTextDocument(doc);

  console.log('RSM demo started');
};

await initLocaleLoader();

await startDemo();
